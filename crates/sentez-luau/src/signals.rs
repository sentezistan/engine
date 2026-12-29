//! `RBXScriptSignal` and `RBXScriptConnection`.
//!
//! Signals are identified by `(owner instance, event name)`; any Rust code can fire one with
//! [`fire`]. The DOM pump in `runtime.rs` uses this for ChildAdded, Changed, etc.

mod dom;
mod timing;

pub use dom::pump_dom_events;

use crate::scheduler;
use crate::shared::Shared;
use mlua::{
    Function, Lua, MetaMethod, MultiValue, UserData, UserDataFields, UserDataMethods, Value,
};
use sentez_types::InstanceId;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use timing::Timing;

struct Connection {
    id: u64,
    func: Function,
    once: bool,
    script: Option<InstanceId>,
    /// Cleared by `Disconnect`, which also reaches a fire that is already under way.
    live: Rc<Cell<bool>>,
}

/// A handler picked up by a fire: function, owning script, still connected.
type Pending = (Function, Option<InstanceId>, Rc<Cell<bool>>);

#[derive(Default)]
pub struct SignalHub {
    timing: Timing,
    pumping: bool,
    next_id: u64,
    handlers: HashMap<InstanceId, HashMap<String, Vec<Connection>>>,
}

impl SignalHub {
    pub(crate) fn for_place(dm: &sentez_dom::DataModel) -> Self {
        Self {
            timing: Timing::for_place(dm),
            ..Self::default()
        }
    }

    fn connect(
        &mut self,
        owner: InstanceId,
        name: &str,
        func: Function,
        once: bool,
        script: Option<InstanceId>,
    ) -> (u64, Rc<Cell<bool>>) {
        self.next_id += 1;
        let id = self.next_id;
        let live = Rc::new(Cell::new(true));
        self.handlers
            .entry(owner)
            .or_default()
            .entry(name.to_owned())
            .or_default()
            .push(Connection {
                id,
                func,
                once,
                script,
                live: live.clone(),
            });
        (id, live)
    }
    fn disconnect(&mut self, owner: InstanceId, name: &str, id: u64) {
        let Some(map) = self.handlers.get_mut(&owner) else {
            return;
        };
        if let Some(list) = map.get_mut(name) {
            list.retain(|c| c.id != id);
            if list.is_empty() {
                map.remove(name);
            }
        }
        if map.is_empty() {
            self.handlers.remove(&owner);
        }
    }

    fn is_connected(&self, owner: InstanceId, name: &str, id: u64) -> bool {
        self.handlers
            .get(&owner)
            .and_then(|m| m.get(name))
            .is_some_and(|list| list.iter().any(|c| c.id == id))
    }

    /// Live connections and the signals that hold them, for leak checks.
    pub fn counts(&self) -> [usize; 2] {
        [
            self.handlers
                .values()
                .flat_map(|m| m.values())
                .map(Vec::len)
                .sum(),
            self.handlers.values().map(HashMap::len).sum(),
        ]
    }
    fn has_listeners(&self, owner: InstanceId, name: &str) -> bool {
        self.handlers
            .get(&owner)
            .and_then(|m| m.get(name))
            .is_some_and(|l| !l.is_empty())
    }
    /// Snapshot of handlers; `Once` handlers are removed so they cannot fire twice.
    fn take_for_fire(&mut self, owner: InstanceId, name: &str) -> Vec<Pending> {
        let Some(list) = self.handlers.get_mut(&owner).and_then(|m| m.get_mut(name)) else {
            return Vec::new();
        };
        let funcs = list
            .iter()
            .map(|c| (c.func.clone(), c.script, c.live.clone()))
            .collect();
        list.retain(|c| !c.once);
        if list.is_empty() {
            if let Some(map) = self.handlers.get_mut(&owner) {
                map.remove(name);
                if map.is_empty() {
                    self.handlers.remove(&owner);
                }
            }
        }
        funcs
    }
    pub fn clear(&mut self) {
        self.handlers.clear();
    }
    /// Disconnects what destroyed scripts connected.
    pub fn forget_scripts(&mut self, scripts: &HashSet<InstanceId>) {
        for list in self.handlers.values_mut().flat_map(|m| m.values_mut()) {
            list.retain(|c| !c.script.is_some_and(|s| scripts.contains(&s)));
        }
        self.prune();
    }
    fn prune(&mut self) {
        self.handlers.retain(|_, m| {
            m.retain(|_, list| !list.is_empty());
            !m.is_empty()
        });
    }
    pub fn forget_owner(&mut self, owner: InstanceId) {
        self.handlers.remove(&owner);
    }
}

pub fn has_listeners(shared: &Shared, owner: InstanceId, name: &str) -> bool {
    shared.signals.borrow().has_listeners(owner, name)
}

/// Runs every handler of `(owner, name)` in its own coroutine, like Roblox does.
pub fn fire(lua: &Lua, shared: &Rc<Shared>, owner: InstanceId, name: &str, args: MultiValue) {
    let (funcs, deferred) = {
        let mut hub = shared.signals.borrow_mut();
        let funcs = hub.take_for_fire(owner, name);
        if funcs.is_empty() {
            return;
        }
        (funcs, hub.timing.defers(name, &args))
    };
    for (f, script, live) in funcs {
        if !live.get() {
            continue;
        }
        match lua.create_thread(f) {
            Ok(thread) if deferred => shared.scheduler.borrow_mut().push(scheduler::Scheduled {
                thread,
                at: shared.time.get(),
                wake: scheduler::Wake::Signal {
                    args: args.clone(),
                    live,
                },
                script,
            }),
            Ok(t) => shared.run_as(script, || scheduler::resume(lua, shared, t, args.clone())),
            Err(e) => shared.log(crate::log::LogKind::Error, e.to_string()),
        }
    }
}

pub struct LSignal {
    pub shared: Rc<Shared>,
    pub owner: InstanceId,
    pub name: String,
}

impl UserData for LSignal {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "RBXScriptSignal");
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        for alias in [
            sentez_types::names::Connect,
            sentez_types::names::ConnectParallel,
        ] {
            methods.add_method(alias, |lua, this, f: Function| connect(lua, this, f, false));
        }
        methods.add_method(sentez_types::names::Once, |lua, this, f: Function| {
            connect(lua, this, f, true)
        });
        // `Wait` yields, so it lives in Luau; see `luau/prelude.luau` (`signal_wait`).
        methods.add_meta_method(
            MetaMethod::Index,
            |lua, _this, key: String| -> mlua::Result<Value> {
                if key == sentez_types::names::Wait {
                    let prelude: mlua::Table = lua.named_registry_value("sentez.prelude")?;
                    return Ok(Value::Function(prelude.get("signal_wait")?));
                }
                Ok(Value::Nil)
            },
        );
    }
}

pub(crate) fn connect(
    lua: &Lua,
    sig: &LSignal,
    f: Function,
    once: bool,
) -> mlua::Result<mlua::AnyUserData> {
    let (id, live) = sig.shared.signals.borrow_mut().connect(
        sig.owner,
        &sig.name,
        f,
        once,
        sig.shared.running.get(),
    );
    lua.create_userdata(LConnection {
        shared: sig.shared.clone(),
        owner: sig.owner,
        name: sig.name.clone(),
        id,
        live,
    })
}

pub struct LConnection {
    owner: InstanceId,
    name: String,
    shared: Rc<Shared>,
    id: u64,
    live: Rc<Cell<bool>>,
}

impl UserData for LConnection {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, "RBXScriptConnection");
        fields.add_field_method_get(sentez_types::names::Connected, |_, this| {
            Ok(this
                .shared
                .signals
                .borrow()
                .is_connected(this.owner, &this.name, this.id))
        });
    }
    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method("Disconnect", |_, this, ()| {
            this.live.set(false);
            this.shared
                .signals
                .borrow_mut()
                .disconnect(this.owner, &this.name, this.id);
            Ok(())
        });
    }
}

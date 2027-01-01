//! Live query handles. Only the changed subtree is reconsidered after a move.

use super::*;
use crate::api::{arguments, selector::Selector};
use crate::scheduler::{Scheduled, Wake};
use mlua::{AnyUserData, Function, MetaMethod, UserData, UserDataFields, UserDataMethods};
use sentez_dom::DomEvent;
use sentez_types::text;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};
use std::rc::Weak;

pub(crate) struct Entry {
    state: Rc<Collection>,
    handle: AnyUserData,
}

struct Collection {
    shared: Weak<Shared>,
    owner: Option<InstanceId>,
    root: InstanceId,
    query: String,
    selector: Selector,
    members: RefCell<BTreeSet<InstanceId>>,
    pending: RefCell<BTreeSet<InstanceId>>,
    callbacks: RefCell<HashMap<&'static str, Function>>,
    live: Rc<Cell<bool>>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        if self.state.live.get() {
            self.state.close();
        }
    }
}

struct Handle(Rc<Collection>);

impl Collection {
    fn runtime(&self) -> mlua::Result<Rc<Shared>> {
        self.shared
            .upgrade()
            .filter(|_| self.live.get())
            .ok_or_else(|| mlua::Error::runtime(text::get("luau_collection.dead")))
    }

    fn enqueue(&self, lua: &Lua, shared: &Shared, f: Function, wake: Wake) -> mlua::Result<()> {
        shared.scheduler.borrow_mut().push(Scheduled {
            thread: lua.create_thread(f)?,
            at: shared.time.get(),
            script: self.owner,
            wake,
        });
        Ok(())
    }

    fn notify(
        &self,
        lua: &Lua,
        shared: &Rc<Shared>,
        event: &str,
        id: InstanceId,
        key: Option<&str>,
    ) -> mlua::Result<()> {
        let Some(f) = self.callbacks.borrow().get(event).cloned() else {
            return Ok(());
        };
        let mut args = MultiValue::from_iter([instance_to_lua(lua, shared, id)?]);
        if let Some(name) = key {
            args.push_back(Value::String(lua.create_string(name)?));
        }
        let wake = if event == n::OnRemoved {
            // Explicit destruction still owes members their final removal callback.
            Wake::Call(args)
        } else {
            Wake::Signal {
                args,
                live: self.live.clone(),
            }
        };
        self.enqueue(lua, shared, f, wake)
    }

    fn refresh(
        &self,
        lua: &Lua,
        shared: &Rc<Shared>,
        id: InstanceId,
        key: Option<&str>,
    ) -> mlua::Result<()> {
        if let Some(name) = key {
            if !self.selector.depends_on_property(name) {
                if self.members.borrow().contains(&id) {
                    self.notify(lua, shared, n::OnChanged, id, key)?;
                }
                return Ok(());
            }
        }
        let matches = self.selector.matches(&shared.dm.borrow(), self.root, id);
        if matches {
            if self.members.borrow_mut().insert(id) {
                self.notify(lua, shared, n::OnAdded, id, None)?;
            }
            if key.is_some() {
                self.notify(lua, shared, n::OnChanged, id, key)?;
            }
        } else if self.members.borrow_mut().remove(&id) {
            self.pending.borrow_mut().remove(&id);
            self.notify(lua, shared, n::OnRemoved, id, None)?;
        }
        Ok(())
    }

    fn close(&self) {
        self.live.set(false);
        self.callbacks.borrow_mut().clear();
        self.members.borrow_mut().clear();
        self.pending.borrow_mut().clear();
    }
}

impl UserData for Handle {
    fn add_fields<F: UserDataFields<Self>>(fields: &mut F) {
        fields.add_meta_field(MetaMethod::Type, n::CollectionHandle);
        fields.add_field_method_get(n::Query, |_, this| {
            this.0.runtime()?;
            Ok(this.0.query.clone())
        });
        fields.add_field_method_get(n::Root, |lua, this| {
            instance_to_lua(lua, &this.0.runtime()?, this.0.root)
        });
        for event in [n::OnAdded, n::OnRemoved, n::OnChanged] {
            fields.add_field_method_set(event, move |_, this, callback: Function| {
                this.0.runtime()?;
                let mut callbacks = this.0.callbacks.borrow_mut();
                if callbacks.contains_key(event) {
                    return Err(mlua::Error::runtime(text::fill(
                        "luau_collection.duplicate",
                        &[&event],
                    )));
                }
                callbacks.insert(event, callback);
                Ok(())
            });
        }
    }

    fn add_methods<M: UserDataMethods<Self>>(methods: &mut M) {
        methods.add_method(n::GetCount, |_, this, ()| {
            this.0.runtime()?;
            Ok(this.0.members.borrow().len())
        });
        methods.add_method("Destroy", |lua, this, ()| {
            let shared = this.0.runtime()?;
            for &id in this.0.members.borrow().iter() {
                this.0.notify(lua, &shared, n::OnRemoved, id, None)?;
            }
            this.0.close();
            shared
                .collections
                .borrow_mut()
                .retain(|e| !Rc::ptr_eq(&e.state, &this.0));
            Ok(())
        });
    }
}

pub(super) fn create(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let query = arguments::string(&args, 0, "CreateCollection")?;
    let selector = Selector::parse(&query)?;
    let shared = &this.shared;
    let root = match args.get(1) {
        None | Some(Value::Nil) => shared
            .dm
            .borrow_mut()
            .get_service(n::Workspace)
            .map_err(mlua::Error::external)?,
        _ => arguments::instance(&args, 1, "CreateCollection")?,
    };
    let initial = selector.select(&shared.dm.borrow(), root);
    let state = Rc::new(Collection {
        shared: Rc::downgrade(shared),
        owner: shared.running.get(),
        root,
        query,
        selector,
        members: RefCell::new(initial.iter().copied().collect()),
        pending: RefCell::new(initial.iter().copied().collect()),
        callbacks: RefCell::default(),
        live: Rc::new(Cell::new(true)),
    });
    let handle = lua.create_userdata(Handle(state.clone()))?;
    if !initial.is_empty() {
        // The script can assign OnAdded immediately after creating the handle.
        let weak = Rc::downgrade(&state);
        let announce = lua.create_function(move |lua, ()| {
            let Some(state) = weak.upgrade().filter(|s| s.live.get()) else {
                return Ok(());
            };
            let shared = state.runtime()?;
            let callback = state.callbacks.borrow().get(n::OnAdded).cloned();
            if let Some(f) = callback {
                for &id in &initial {
                    if state.pending.borrow_mut().remove(&id) {
                        let arg = instance_to_lua(lua, &shared, id)?;
                        crate::scheduler::resume(lua, &shared, lua.create_thread(f.clone())?, arg);
                    }
                }
            }
            state.pending.borrow_mut().clear();
            Ok(())
        })?;
        state.enqueue(lua, shared, announce, Wake::Call(MultiValue::new()))?;
    }
    shared.collections.borrow_mut().push(Entry {
        state,
        handle: handle.clone(),
    });
    ret(lua, handle)
}

pub(super) fn get(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    if matches!(args.front(), Some(Value::Nil)) {
        return ret(lua, lua.create_table()?);
    }
    let id = arguments::instance(&args, 0, "GetCollections")?;
    let entries = this.shared.collections.borrow();
    let matches = entries
        .iter()
        .filter(|entry| entry.state.members.borrow().contains(&id));
    ret(
        lua,
        lua.create_sequence_from(matches.map(|entry| entry.handle.clone()))?,
    )
}

pub(crate) fn update(lua: &Lua, shared: &Rc<Shared>, event: &DomEvent) -> mlua::Result<()> {
    let mut entries = shared.collections.borrow_mut();
    for entry in entries.iter() {
        let state = &entry.state;
        match event {
            DomEvent::Destroying { id } if state.root == *id || state.owner == Some(*id) => {
                state.close()
            }
            DomEvent::AncestryChanged { subtree, .. } => {
                for &id in subtree.iter() {
                    state.refresh(lua, shared, id, None)?;
                }
            }
            DomEvent::DetachedTagChanged { id }
            | DomEvent::TagChanged { id, .. }
            | DomEvent::AttributeChanged { id, .. }
            | DomEvent::Destroying { id } => state.refresh(lua, shared, *id, None)?,
            DomEvent::PropertyChanged { id, name } => {
                state.refresh(lua, shared, *id, Some(name))?
            }
            _ => {}
        }
    }
    if matches!(event, DomEvent::Destroying { .. }) {
        entries.retain(|e| e.state.live.get());
    }
    Ok(())
}

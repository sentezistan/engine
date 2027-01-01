//! `RunService:BindToRenderStep` / `UnbindFromRenderStep` and their per-frame dispatch.

use super::super::arguments::*;
use super::super::{ret, Registry};
use crate::instance::InstanceRef;
use crate::scheduler;
use crate::shared::Shared;
use mlua::{Lua, MultiValue, Value};
use sentez_types::InstanceId;
use std::cell::Cell;
use std::collections::HashSet;
use std::rc::Rc;

struct Binding {
    active: Cell<bool>,
    name: String,
    priority: i32,
    callback: mlua::Function,
    script: Option<InstanceId>,
}

/// The frame holds a cheap snapshot even if a callback changes the bindings.
#[derive(Default)]
pub(crate) struct Bindings {
    entries: Rc<Vec<Rc<Binding>>>,
}

impl Bindings {
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    pub(crate) fn clear(&mut self) {
        self.remove_where(|_| true);
    }

    pub(crate) fn forget_scripts(&mut self, destroyed: &HashSet<InstanceId>) {
        self.remove_where(|entry| entry.script.is_some_and(|id| destroyed.contains(&id)));
    }

    fn remove_where(&mut self, matches: impl Fn(&Binding) -> bool) {
        // A callback may still be walking the old snapshot. Invalidate its entries too.
        Rc::make_mut(&mut self.entries).retain(|entry| {
            if matches(entry) {
                entry.active.set(false);
                return false;
            }
            true
        });
    }
}

type R = mlua::Result<MultiValue>;

fn bind(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "BindToRenderStep")?;
    let priority = number(&args, 1, "BindToRenderStep")? as i32;
    let Some(Value::Function(f)) = args.get(2) else {
        return Err(mlua::Error::runtime(sentez_types::text::get(
            "luau_render_step.invalid_argument_to_bindtorenderstep",
        )));
    };
    let mut steps = this.shared.render_steps.borrow_mut();
    let entries = Rc::make_mut(&mut steps.entries);
    let index = entries.partition_point(|entry| (entry.priority, &entry.name) <= (priority, &name));
    entries.insert(
        index,
        Rc::new(Binding {
            active: Cell::new(true),
            name,
            priority,
            callback: f.clone(),
            script: this.shared.running.get(),
        }),
    );
    ret(lua, ())
}

fn unbind(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "UnbindFromRenderStep")?;
    this.shared
        .render_steps
        .borrow_mut()
        .remove_where(|entry| entry.name == name);
    ret(lua, ())
}

/// Calls every bound function in priority order, each in its own coroutine.
pub fn run(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    let bound = shared.render_steps.borrow().entries.clone();
    for entry in bound.iter() {
        if !entry.active.get()
            || entry
                .script
                .is_some_and(|id| !shared.dm.borrow().exists(id))
        {
            continue;
        }
        match lua.create_thread(entry.callback.clone()) {
            Ok(thread) => {
                shared.run_as(entry.script, || scheduler::resume(lua, shared, thread, dt))
            }
            Err(error) => shared.log_error(&error),
        }
    }
}

pub fn register(r: &mut Registry) {
    r.method(sentez_types::names::RunService, "BindToRenderStep", bind);
    r.method(
        sentez_types::names::RunService,
        "UnbindFromRenderStep",
        unbind,
    );
}

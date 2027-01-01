//! A scene owns one cloned tree. Other Workspace objects outlive transitions.
use super::{arguments, ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::runtime::{compile, script_jobs};
use crate::{scheduler, signals, RunMode};
use mlua::{Error, Lua, MultiValue, Result, Value};
use sentez_dom::prefab;
use sentez_types::{names as n, text, InstanceId};

type Reply = Result<MultiValue>;

fn active(lua: &Lua, this: &InstanceRef, _: MultiValue) -> Reply {
    match this.shared.active_scene.get() {
        Some(id) if this.shared.dm.borrow().exists(id) => {
            ret(lua, instance_to_lua(lua, &this.shared, id)?)
        }
        _ => ret(lua, Value::Nil),
    }
}

fn transition(this: &InstanceRef, change: impl FnOnce() -> Reply) -> Reply {
    if this.shared.mode.get() == RunMode::Edit {
        return Err(Error::runtime(text::get("scene.edit")));
    }
    if this.shared.changing_scene.replace(true) {
        return Err(Error::runtime(text::get("scene.transition")));
    }
    let result = change();
    this.shared.changing_scene.set(false);
    result
}

fn remove_active(lua: &Lua, this: &InstanceRef) {
    let s = &this.shared;
    if let Some(root) = s.active_scene.take() {
        s.dm.borrow_mut().destroy(root);
        signals::pump_dom_events(lua, s);
        signals::fire(lua, s, this.id, n::SceneUnloaded, MultiValue::new());
    }
}

fn unload(lua: &Lua, this: &InstanceRef, _: MultiValue) -> Reply {
    transition(this, || {
        remove_active(lua, this);
        ret(lua, ())
    })
}

fn keep(lua: &Lua, this: &InstanceRef, args: MultiValue) -> Reply {
    let id = arguments::instance(&args, 0, "Keep")?;
    let mut dm = this.shared.dm.borrow_mut();
    let root = this.shared.active_scene.get();
    if !root.is_some_and(|r| dm.is_descendant_of(id, r)) {
        return Err(Error::runtime(text::get("scene.keep")));
    }
    let ws = dm.find_service(n::Workspace).ok_or_else(|| Error::runtime(text::get("scene.workspace")))?;
    dm.set_parent(id, Some(ws)).map_err(Error::external)?;
    ret(lua, ())
}

fn load(lua: &Lua, this: &InstanceRef, args: MultiValue) -> Reply {
    let source = arguments::instance(&args, 0, "LoadScene")?;
    transition(this, || load_tree(lua, this, source))
}

fn load_tree(lua: &Lua, this: &InstanceRef, source: InstanceId) -> Reply {
    let s = &this.shared;
    let (root, ws, jobs) = {
        let mut dm = s.dm.borrow_mut();
        if !dm.is_a(source, n::Scene)
            || s.active_scene.get().is_some_and(|r| dm.is_descendant_of(source, r))
        {
            return Err(Error::runtime(text::get("scene.source")));
        }
        let ws = dm.find_service(n::Workspace).ok_or_else(|| Error::runtime(text::get("scene.workspace")))?;
        let root = prefab::instantiate(&mut dm, source).map_err(Error::runtime)?;
        let jobs = script_jobs(&dm, s.mode.get(), prefab::nodes(&dm, root), Some(n::Workspace));
        (root, ws, jobs)
    };
    // Compile before replacing the current level. No script runs against a partial tree.
    let mut threads = Vec::with_capacity(jobs.len());
    for (id, name, src) in jobs {
        let prepared = compile(lua, s, &src, &name, Some(id)).and_then(|f| lua.create_thread(f));
        match prepared {
            Ok(thread) => threads.push((id, thread)),
            Err(error) => {
                s.dm.borrow_mut().destroy(root);
                return Err(error);
            }
        }
    }
    remove_active(lua, this);
    s.dm.borrow_mut().set_parent(root, Some(ws)).map_err(Error::external)?;
    s.active_scene.set(Some(root));
    signals::pump_dom_events(lua, s);
    for (id, thread) in threads {
        if s.dm.borrow().is_in_game(id) {
            s.run_as(Some(id), || scheduler::resume(lua, s, thread, ()));
        }
    }
    if s.active_scene.get() != Some(root) {
        return Err(Error::runtime(text::get("scene.source")));
    }
    let value = instance_to_lua(lua, s, root)?;
    signals::fire(lua, s, this.id, n::SceneLoaded, ret(lua, value.clone())?);
    ret(lua, value)
}

pub fn register(r: &mut Registry) {
    r.method(n::SceneService, "GetActiveScene", active);
    r.method(n::SceneService, "LoadScene", load);
    r.method(n::SceneService, "UnloadScene", unload);
    r.method(n::SceneService, "Keep", keep);
}

//! Tag queries and membership signals for CollectionService.

mod handle;
use super::{instance, ret, MethodFn, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use crate::signals;
pub(crate) use handle::{update, Entry};
use mlua::{FromLuaMulti, Lua, MultiValue, UserDataRef, Value};
use sentez_types::{names as n, InstanceId};
use std::rc::Rc;

type R = mlua::Result<MultiValue>;

fn get_tagged(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let ids = this.shared.dm.borrow().tagged(&tag);
    let result = lua.create_table_with_capacity(ids.len(), 0)?;
    for (i, id) in ids.into_iter().enumerate() {
        result.raw_set(i + 1, instance_to_lua(lua, &this.shared, id)?)?;
    }
    ret(lua, result)
}

fn get_all_tags(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.dm.borrow().all_tags())
}

fn on_instance(lua: &Lua, args: MultiValue, method: MethodFn) -> R {
    let (inst, rest): (UserDataRef<InstanceRef>, MultiValue) =
        FromLuaMulti::from_lua_multi(args, lua)?;
    method(lua, &inst, rest)
}

fn signal_name(tag: &str, present: bool) -> String {
    let event = if present { n::TagAdded } else { n::TagRemoved };
    format!("{event}:{tag}")
}

fn membership_signal(lua: &Lua, this: &InstanceRef, args: MultiValue, present: bool) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    instance::signal(lua, this, signal_name(&tag, present))
}

pub(crate) fn membership_changed(
    lua: &Lua,
    shared: &Rc<Shared>,
    id: InstanceId,
    tag: &str,
    present: bool,
) -> mlua::Result<()> {
    // A tag is announced only on first use, even if its last member later leaves.
    let first_use = present && shared.known_tags.borrow_mut().insert(tag.to_owned());
    let Some(service) = shared.dm.borrow().find_service(n::CollectionService) else {
        return Ok(());
    };
    if first_use && signals::has_listeners(shared, service, n::TagAdded) {
        let args = MultiValue::from_iter([Value::String(lua.create_string(tag)?)]);
        signals::fire(lua, shared, service, n::TagAdded, args);
    }
    let name = signal_name(tag, present);
    if signals::has_listeners(shared, service, &name) {
        let args = MultiValue::from_iter([instance_to_lua(lua, shared, id)?]);
        signals::fire(lua, shared, service, &name, args);
    }
    Ok(())
}

pub fn register(r: &mut Registry) {
    let service = n::CollectionService;
    r.method(service, "CreateCollection", handle::create);
    r.method(service, "GetCollections", handle::get);
    r.method(service, "GetTagged", get_tagged);
    r.method(service, "GetAllTags", get_all_tags);
    r.method(service, "GetInstanceAddedSignal", |lua, this, args| {
        membership_signal(lua, this, args, true)
    });
    r.method(service, "GetInstanceRemovedSignal", |lua, this, args| {
        membership_signal(lua, this, args, false)
    });
    r.method(service, "AddTag", |lua, _, args| {
        on_instance(lua, args, instance::add_tag)
    });
    r.method(service, "RemoveTag", |lua, _, args| {
        on_instance(lua, args, instance::remove_tag)
    });
    r.method(service, "HasTag", |lua, _, args| {
        on_instance(lua, args, instance::has_tag)
    });
    r.method(service, "GetTags", |lua, _, args| {
        on_instance(lua, args, instance::get_tags)
    });
}

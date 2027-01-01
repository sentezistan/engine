use super::{instance, ret, Registry};
use crate::convert::variant_to_lua;
use crate::instance::InstanceRef;
use mlua::{FromLuaMulti, Lua, MultiValue, Value};
use sentez_types::names as n;

type Result = mlua::Result<MultiValue>;

fn get(lua: &Lua, this: &InstanceRef, args: MultiValue) -> Result {
    let field = String::from_lua_multi(args, lua)?;
    let value = this
        .shared
        .dm
        .borrow()
        .resource_field(this.id, &field)
        .map_err(mlua::Error::external)?
        .clone();
    ret(lua, variant_to_lua(lua, &this.shared, &value)?)
}

fn set(lua: &Lua, this: &InstanceRef, args: MultiValue) -> Result {
    let (field, value): (String, Value) = FromLuaMulti::from_lua_multi(args, lua)?;
    let value = instance::attribute_value(&value)?;
    this.shared
        .dm
        .borrow_mut()
        .set_resource_field(this.id, &field, Some(value))
        .map_err(mlua::Error::external)?;
    ret(lua, ())
}

fn reset(lua: &Lua, this: &InstanceRef, args: MultiValue) -> Result {
    let field = String::from_lua_multi(args, lua)?;
    this.shared
        .dm
        .borrow_mut()
        .set_resource_field(this.id, &field, None)
        .map_err(mlua::Error::external)?;
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(n::CustomResource, "GetField", get);
    r.method(n::CustomResource, "SetField", set);
    r.method(n::CustomResource, "ResetField", reset);
}

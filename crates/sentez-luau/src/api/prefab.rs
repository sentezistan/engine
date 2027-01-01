use super::{ret, Registry};
use crate::instance::{instance_to_lua, InstanceRef};
use mlua::{Lua, MultiValue};

fn instantiate(lua: &Lua, this: &InstanceRef, _: MultiValue) -> mlua::Result<MultiValue> {
    let id = sentez_dom::prefab::instantiate(&mut this.shared.dm.borrow_mut(), this.id)
        .map_err(mlua::Error::runtime)?;
    ret(lua, instance_to_lua(lua, &this.shared, id)?)
}

pub fn register(r: &mut Registry) {
    r.method(sentez_types::names::Prefab, "Instantiate", instantiate);
}

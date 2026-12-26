//! `DataModel` (game) members.

use super::{ret, Registry};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
type R = mlua::Result<MultiValue>;

fn is_loaded(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, true)
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::DataModel,
        sentez_types::names::IsLoaded,
        is_loaded,
    );
}

//! Script-API calls on instances shared by the gameplay classes, and the player config.
use super::humanoid::engine;
use mlua::{AnyUserData as U, Lua, ObjectLike, Result, Table};

pub(super) fn config(lua: &Lua) -> Result<Table> {
    engine(lua)?.get::<Table>("config")?.get("player")
}
pub(super) fn create(lua: &Lua, class: &str, parent: &U) -> Result<U> {
    let o = engine(lua)?.call_function::<U>("create", class)?;
    o.set("Parent", parent)?;
    Ok(o)
}
pub(super) fn children(o: &U, recursive: bool) -> Result<Vec<U>> {
    o.call_method::<Table>(
        if recursive {
            "GetDescendants"
        } else {
            "GetChildren"
        },
        (),
    )?
    .sequence_values()
    .collect()
}
pub(super) fn find(o: &U, class: &str) -> Result<Option<U>> {
    o.call_method("FindFirstChildOfClass", class)
}

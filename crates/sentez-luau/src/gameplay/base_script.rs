//! `LocalScript` / `Script` starting after their container is filled.
use super::{humanoid::engine, instance_calls::children};
use mlua::{AnyUserData as U, Lua, ObjectLike, Result};

pub(super) fn scripts(lua: &Lua, dest: &U) -> Result<()> {
    run_scripts(lua, children(dest, true)?)
}

pub(super) fn run_scripts(lua: &Lua, items: Vec<U>) -> Result<()> {
    for o in items {
        if (o.call_method::<bool>("IsA", "LocalScript")?
            || o.call_method::<bool>("IsA", "Script")?)
            && !o.get::<bool>("Disabled")?
        {
            engine(lua)?.call_function::<()>("run", (&o, o.get::<String>("Source")?))?
        }
    }
    Ok(())
}

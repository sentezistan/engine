//! Helpers shared by the gameplay classes: config, instance creation and template copies.
use super::humanoid::{engine, service};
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
pub(super) fn copy(lua: &Lua, group: &str, dest: &U) -> Result<()> {
    let Some(src) =
        service(lua, "StarterPlayer")?.call_method::<Option<U>>("FindFirstChild", group)?
    else {
        return Ok(());
    };
    for item in children(&src, false)?.into_iter().rev() {
        if item.get::<bool>("Archivable")?
            && dest
                .call_method::<Option<U>>("FindFirstChild", item.get::<String>("Name")?)?
                .is_none()
        {
            item.call_method::<U>("Clone", ())?.set("Parent", dest)?
        }
    }
    Ok(())
}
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

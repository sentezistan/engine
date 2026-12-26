//! Spawn templates and per-join/per-character script copies.
use super::humanoid::{engine, service};
use crate::datatypes::LCFrame;
use mlua::{AnyUserData as U, Lua, ObjectLike, Result, Table};
use sentez_types::CFrame;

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
pub(super) fn spawn(lua: &Lua, cf: CFrame) -> Result<Option<(U, U)>> {
    let starter = service(lua, "StarterPlayer")?;
    let player = config(lua)?;
    let settings = &*sentez_dom::character::CONFIG;
    let message = player
        .get::<Table>("messages")?
        .get::<String>("invalid_character")?;
    let invalid = || mlua::Error::runtime(message.clone());
    let Some(t) =
        starter.call_method::<Option<U>>("FindFirstChild", settings.starter_character.as_str())?
    else {
        return Ok(None);
    };
    if !t.call_method::<bool>("IsA", "Model")? || !t.get::<bool>("Archivable")? {
        return Err(invalid());
    }
    if find(&t, "Humanoid")?.is_none() {
        return Err(invalid());
    }
    let c = t.call_method::<U>("Clone", ())?;
    let h = find(&c, "Humanoid")?;
    let root = c
        .call_method::<Option<U>>("FindFirstChild", settings.root_name.as_str())?
        .or(c.get::<Option<U>>("PrimaryPart")?);
    if let (Some(h), Some(root)) = (h, root) {
        if root.call_method::<bool>("IsA", "BasePart")?
            && root.call_method::<bool>("IsDescendantOf", &c)?
        {
            if c.get::<Option<U>>("PrimaryPart")?.is_none() {
                c.set("PrimaryPart", root)?;
            }
            c.call_method::<()>("PivotTo", LCFrame(cf))?;
            return Ok(Some((c, h)));
        }
    }
    c.call_method::<()>("Destroy", ())?;
    Err(invalid())
}

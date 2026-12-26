//! `ForceField`: the temporary shield a spawn grants.
use super::*;

pub(super) fn protect(lua: &Lua, character: &U, duration: f64) -> Result<()> {
    let shield = create(lua, "ForceField", character)?;
    service(lua, "Debris")?.call_method::<()>("AddItem", (shield, duration))
}

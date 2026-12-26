//! `PlayerGui` / `Backpack` refilling from the starter containers.

use super::*;

pub(super) fn persistent_gui(item: &U) -> Result<bool> {
    Ok(
        item.call_method::<bool>("IsA", n::LayerCollector)?
            && !item.get::<bool>(n::ResetOnSpawn)?,
    )
}

pub(super) fn refill(lua: &Lua, p: &U, source: &str, class: &str) -> Result<()> {
    let gui = class == n::PlayerGui;
    let starter = service(lua, source)?;
    let existing = find(p, class)?;
    let first = gui && (existing.is_none() || !appearance(lua)?.get::<bool>(n::PlayerGui)?);
    if gui && !first && !starter.get::<bool>(n::ResetPlayerGuiOnSpawn)? {
        return Ok(());
    }
    let dest = match existing {
        Some(o) => o,
        None => create(lua, class, p)?,
    };
    if !first {
        for item in children(&dest, false)? {
            if !gui || !persistent_gui(&item)? {
                item.call_method::<()>("Destroy", ())?
            }
        }
    }
    let mut added = Vec::new();
    for item in children(&starter, false)? {
        if !item.get::<bool>("Archivable")? || (gui && !first && persistent_gui(&item)?) {
            continue;
        }
        let copy = item.call_method::<U>("Clone", ())?;
        copy.set("Parent", &dest)?;
        added.push(copy.clone());
        added.extend(children(&copy, true)?);
    }
    if gui {
        appearance(lua)?.set(n::PlayerGui, true)?;
    }
    run_scripts(lua, added)
}

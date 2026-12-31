//! Player-owned containers exist before PlayerAdded, even without a character.
use super::*;

const CONTAINERS: [(&str, &str); 2] =
    [(n::StarterGui, n::PlayerGui), (n::StarterPack, n::Backpack)];
const FILLED: &str = "starterContainersFilled";

pub(super) fn prepare(lua: &Lua, player: &U) -> Result<()> {
    let state = lua.create_table()?;
    for (_, class) in CONTAINERS {
        create(lua, class, player)?;
        state.set(class, false)?;
    }
    lua.set_named_registry_value(FILLED, state)
}

pub(super) fn finish_join(lua: &Lua, player: &U) -> Result<()> {
    // PlayerAdded or a starter script may already have loaded a character.
    let state = lua.named_registry_value::<Table>(FILLED)?;
    for (source, class) in CONTAINERS {
        if !state.get::<bool>(class)? {
            refill(lua, player, source, class, &state)?;
        }
    }
    Ok(())
}

pub(super) fn on_spawn(lua: &Lua, player: &U) -> Result<()> {
    let state = lua.named_registry_value::<Table>(FILLED)?;
    for (source, class) in CONTAINERS {
        refill(lua, player, source, class, &state)?;
    }
    Ok(())
}

fn refill(lua: &Lua, p: &U, source: &str, class: &str, state: &Table) -> Result<()> {
    let gui = class == n::PlayerGui;
    let starter = service(lua, source)?;
    let existing = find(p, class)?;
    let first = existing.is_none() || !state.get::<bool>(class)?;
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
    state.set(class, true)?;
    run_scripts(lua, added)
}

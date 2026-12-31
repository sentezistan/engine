//! Local prompt activation. Release the input borrow before any script callback.
mod target;

use super::*;
use crate::datatypes::LEnumItem;
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use sentez_types::{names as n, InstanceId};
use target::Viewer;

#[derive(Default)]
pub(super) struct Prompts {
    candidates: target::Candidates,
    active: BTreeMap<InstanceId, Hold>,
}

#[derive(Clone)]
struct Hold {
    player: U,
    character: InstanceId,
    prompt: U,
    key: Option<i32>,
    remaining: f64,
}

fn viewer(lua: &Lua) -> Result<Option<(U, Viewer)>> {
    let Some((player, position)) = local_root(lua)? else {
        return Ok(None);
    };
    let character = player.get::<U>(n::Character)?.borrow::<InstanceRef>()?.id;
    let cutoff = config(lua)?
        .get::<Table>("input")?
        .get("prompt_transparency_cutoff")?;
    Ok(Some((
        player,
        Viewer {
            character,
            position,
            cutoff,
        },
    )))
}

fn begin(lua: &Lua, prompt: U, player: U, character: InstanceId, key: Option<i32>) -> Result<()> {
    let id = prompt.borrow::<InstanceRef>()?.id;
    let remaining = prompt
        .get::<Option<f64>>(n::HoldDuration)?
        .unwrap_or_default();
    let event = if remaining > 0. {
        n::PromptButtonHoldBegan
    } else {
        n::Triggered
    };
    {
        let mut input = lua.app_data_mut::<Input>().unwrap();
        let active = &mut input.prompts.active;
        let std::collections::btree_map::Entry::Vacant(entry) = active.entry(id) else {
            return Ok(());
        };
        entry.insert(Hold {
            player: player.clone(),
            character,
            prompt: prompt.clone(),
            key,
            remaining,
        });
    }
    fire(lua, &prompt, event, player)
}

fn release(lua: &Lua, id: InstanceId) -> Result<()> {
    let hold = lua
        .app_data_mut::<Input>()
        .unwrap()
        .prompts
        .active
        .remove(&id);
    if let Some(hold) = hold {
        let event = if hold.remaining > 0. {
            n::PromptButtonHoldEnded
        } else {
            n::TriggerEnded
        };
        fire(lua, &hold.prompt, event, hold.player)?;
    }
    Ok(())
}

pub(super) fn keyboard(lua: &Lua, code: &U, pressed: bool) -> Result<()> {
    let key = code.borrow::<LEnumItem>()?.value;
    let previous = lua
        .app_data_ref::<Input>()
        .unwrap()
        .prompts
        .active
        .iter()
        .find_map(|(&id, hold)| (hold.key == Some(key)).then_some(id));
    if let Some(id) = previous {
        return if pressed { Ok(()) } else { release(lua, id) };
    }
    if !pressed {
        return Ok(());
    }
    let Some((player, viewer)) = viewer(lua)? else {
        return Ok(());
    };
    let shared = player.borrow::<InstanceRef>()?.shared.clone();
    let ids = lua
        .app_data_mut::<Input>()
        .unwrap()
        .prompts
        .candidates
        .matching(&shared.dm.borrow(), key);
    let nearest = ids
        .into_iter()
        .filter_map(|id| viewer.distance(&shared, id).map(|distance| (id, distance)))
        .min_by(|a, b| a.1.total_cmp(&b.1));
    if let Some((id, _)) = nearest {
        if let Value::UserData(prompt) = instance_to_lua(lua, &shared, id)? {
            begin(lua, prompt, player, viewer.character, Some(key))?;
        }
    }
    Ok(())
}

pub(crate) fn step(lua: &Lua, shared: &Shared, dt: f64) -> Result<()> {
    let ids: Vec<_> = {
        let input = lua.app_data_ref::<Input>().unwrap();
        if input.prompts.active.is_empty() {
            return Ok(());
        }
        input.prompts.active.keys().copied().collect()
    };
    let current = viewer(lua)?;
    for id in ids {
        let Some((_, viewer)) = &current else {
            release(lua, id)?;
            continue;
        };
        let valid = viewer.distance(shared, id).is_some();
        let completed = {
            let mut input = lua.app_data_mut::<Input>().unwrap();
            let Some(hold) = input.prompts.active.get_mut(&id) else {
                continue;
            };
            if !valid || viewer.character != hold.character {
                drop(input);
                release(lua, id)?;
                continue;
            }
            if hold.remaining <= 0. {
                continue;
            }
            hold.remaining -= dt;
            (hold.remaining <= 0.).then(|| hold.clone())
        };
        if let Some(hold) = completed {
            fire(lua, &hold.prompt, n::PromptButtonHoldEnded, &hold.player)?;
            if lua
                .app_data_ref::<Input>()
                .unwrap()
                .prompts
                .active
                .contains_key(&id)
            {
                fire(lua, &hold.prompt, n::Triggered, hold.player)?;
            }
        }
    }
    Ok(())
}

pub(super) fn install(lua: &Lua, native: &Table) -> Result<()> {
    let api = lua.create_table()?;
    api.set(
        "InputHoldBegin",
        lua.create_function(|lua, prompt: U| {
            if let Some((player, viewer)) = viewer(lua)? {
                begin(lua, prompt, player, viewer.character, None)?;
            }
            Ok(())
        })?,
    )?;
    api.set(
        "InputHoldEnd",
        lua.create_function(|lua, prompt: U| {
            let id = prompt.borrow::<InstanceRef>()?.id;
            release(lua, id)
        })?,
    )?;
    native.set(n::ProximityPrompt, api)
}

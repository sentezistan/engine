//! Local prompt activation. Release the input borrow before any script callback.
mod target;

use super::*;
use crate::datatypes::LEnumItem;
use crate::instance::{instance_to_lua, InstanceRef};
use crate::shared::Shared;
use sentez_types::{names as n, InstanceId};
use target::Viewer;

#[derive(Clone)]
pub struct PromptView {
    pub id: InstanceId,
    pub point: Vector2,
    pub label: String,
    pub progress: f32,
    pub custom: bool,
    key: i32,
}

pub(super) fn cancel_all(lua: &Lua) -> Result<()> {
    let ids: Vec<_> = lua
        .app_data_ref::<Input>()
        .unwrap()
        .prompts
        .active
        .keys()
        .copied()
        .collect();
    for id in ids {
        release(lua, id)?;
    }
    Ok(())
}

#[derive(Default)]
pub(super) struct Prompts {
    candidates: target::Candidates,
    visible: Vec<PromptView>,
    gamepad: bool,
    active: BTreeMap<InstanceId, Hold>,
}

#[derive(Clone)]
struct Hold {
    player: U,
    character: InstanceId,
    prompt: U,
    key: Option<i32>,
    remaining: f64,
    duration: f64,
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
            duration: remaining,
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

pub(crate) fn views(lua: &Lua) -> Vec<PromptView> {
    lua.app_data_ref::<Input>().unwrap().prompts.visible.clone()
}

fn refresh(lua: &Lua, shared: &std::rc::Rc<Shared>) -> Result<Option<(U, Viewer)>> {
    let (ids, gamepad) = {
        let mut input = lua.app_data_mut::<Input>().unwrap();
        let state = &mut input.prompts;
        let ids = state.candidates.ids(&shared.dm.borrow());
        if ids.is_empty() && state.visible.is_empty() && state.active.is_empty() {
            return Ok(None);
        }
        (ids.to_vec(), state.gamepad)
    };
    let current = viewer(lua)?;
    let mut visible = current
        .as_ref()
        .map_or_else(Vec::new, |(_, v)| v.select(shared, &ids, gamepad));
    let (hidden, shown) = {
        let mut input = lua.app_data_mut::<Input>().unwrap();
        let state = &mut input.prompts;
        for view in &mut visible {
            if let Some(hold) = state.active.get(&view.id) {
                if hold.duration > 0. {
                    view.progress = (1. - hold.remaining / hold.duration).clamp(0., 1.) as f32;
                }
            }
        }
        let removed = state
            .visible
            .iter()
            .filter(|v| !visible.iter().any(|new| new.id == v.id))
            .map(|v| v.id)
            .collect::<Vec<_>>();
        let added = visible
            .iter()
            .filter(|v| !state.visible.iter().any(|old| old.id == v.id))
            .map(|v| v.id)
            .collect::<Vec<_>>();
        state.visible = visible;
        (removed, added)
    };
    for id in hidden {
        release(lua, id)?;
        if shared.dm.borrow().exists(id) {
            if let Value::UserData(prompt) = instance_to_lua(lua, shared, id)? {
                fire(lua, &prompt, n::PromptHidden, ())?;
            }
        }
    }
    if !shown.is_empty() {
        let kind = lua
            .globals()
            .get::<U>("Enum")?
            .get::<U>("ProximityPromptInputType")?
            .get::<U>(if gamepad { "Gamepad" } else { "Keyboard" })?;
        for id in shown {
            if let Value::UserData(prompt) = instance_to_lua(lua, shared, id)? {
                fire(lua, &prompt, n::PromptShown, &kind)?;
            }
        }
    }
    Ok(current)
}

pub(crate) fn pointer(lua: &Lua, id: InstanceId, pressed: bool) -> Result<()> {
    if !pressed {
        return release(lua, id);
    }
    if !lua
        .app_data_ref::<Input>()
        .unwrap()
        .prompts
        .visible
        .iter()
        .any(|v| v.id == id && !v.custom)
    {
        return Ok(());
    }
    if let Some((player, v)) = viewer(lua)? {
        let shared = player.borrow::<InstanceRef>()?.shared.clone();
        if let Value::UserData(prompt) = instance_to_lua(lua, &shared, id)? {
            if prompt.get::<bool>(n::ClickablePrompt)? {
                begin(lua, prompt, player, v.character, None)?;
            }
        }
    }
    Ok(())
}

pub(super) fn key_input(lua: &Lua, code: &U, pressed: bool, gamepad: bool) -> Result<()> {
    let key = code.borrow::<LEnumItem>()?.value;
    if !pressed {
        let ids: Vec<_> = lua
            .app_data_ref::<Input>()
            .unwrap()
            .prompts
            .active
            .iter()
            .filter_map(|(&id, h)| (h.key == Some(key)).then_some(id))
            .collect();
        for id in ids {
            release(lua, id)?;
        }
        return Ok(());
    }
    let Some(player) = service(lua, n::Players)?.get::<Option<U>>(n::LocalPlayer)? else {
        return Ok(());
    };
    let shared = player.borrow::<InstanceRef>()?.shared.clone();
    lua.app_data_mut::<Input>().unwrap().prompts.gamepad = gamepad;
    let Some((player, v)) = refresh(lua, &shared)? else {
        return Ok(());
    };
    let ids: Vec<_> = lua
        .app_data_ref::<Input>()
        .unwrap()
        .prompts
        .visible
        .iter()
        .filter(|v| v.key == key)
        .map(|v| v.id)
        .collect();
    for id in ids {
        if let Value::UserData(prompt) = instance_to_lua(lua, &shared, id)? {
            begin(lua, prompt, player.clone(), v.character, Some(key))?;
        }
    }
    Ok(())
}

pub(crate) fn step(lua: &Lua, shared: &std::rc::Rc<Shared>, dt: f64) -> Result<()> {
    let current = refresh(lua, shared)?;
    let ids: Vec<_> = lua
        .app_data_ref::<Input>()
        .unwrap()
        .prompts
        .active
        .keys()
        .copied()
        .collect();
    for id in ids {
        let Some((_, viewer)) = &current else {
            release(lua, id)?;
            continue;
        };
        let valid = lua
            .app_data_ref::<Input>()
            .unwrap()
            .prompts
            .visible
            .iter()
            .any(|v| v.id == id);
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

//! Digital action transitions for a single VM. Callbacks run after all state borrows end.
use super::{fire, service, Lua, Result, Table, U};
use mlua::Error;
use sentez_dom::input_actions::{ActionMap, DEVICES};
use sentez_types::names as n;
use std::collections::{BTreeMap, BTreeSet};

struct State {
    map: ActionMap,
    context: String,
    epoch: u64,
    down: BTreeSet<String>,
    active: BTreeMap<String, String>,
}

type Change = (String, bool, String);

impl State {
    fn pressed(&self, action: &str) -> bool {
        self.active.values().any(|value| value == action)
    }

    fn release(&mut self, button: &str) -> Option<Change> {
        let action = self.active.remove(button)?;
        (!self.pressed(&action)).then(|| (action, false, self.context.clone()))
    }

    fn release_all(&mut self) -> Vec<Change> {
        self.epoch = self.epoch.wrapping_add(1);
        std::mem::take(&mut self.active)
            .into_values()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|action| (action, false, self.context.clone()))
            .collect()
    }

    fn press(&mut self, button: &str, consumed: bool, epoch: u64) -> Option<Change> {
        if self.map.contexts.is_empty() || !self.down.insert(button.into()) {
            return None;
        }
        if consumed || self.epoch != epoch {
            return None;
        }
        let action = self.map.action(&self.context, button)?.to_owned();
        let first = !self.pressed(&action);
        self.active.insert(button.into(), action.clone());
        first.then(|| (action, true, self.context.clone()))
    }

    fn rebind(
        &mut self,
        context: &str,
        button: &str,
        action: Option<&str>,
    ) -> Result<Option<Change>> {
        if self.map.action(context, button) == action {
            return Ok(None);
        }
        if let Some(name) = action {
            self.map.bind(context, button, name).map_err(Error::runtime)?;
        } else if let Some(bindings) = self.map.contexts.get_mut(context) {
            bindings.remove(button);
        }
        if context != self.context {
            return Ok(None);
        }
        self.epoch = self.epoch.wrapping_add(1);
        Ok(self.release(button))
    }
}

fn emit(lua: &Lua, changes: impl IntoIterator<Item = Change>) -> Result<()> {
    for change in changes {
        let owner = service(lua, n::ContextActionService)?;
        fire(lua, &owner, n::ActionChanged, change)?;
    }
    Ok(())
}

pub(super) fn epoch(lua: &Lua) -> u64 {
    lua.app_data_ref::<State>().unwrap().epoch
}

pub(super) fn blur(lua: &Lua) -> Result<()> {
    let changes = {
        let mut state = lua.app_data_mut::<State>().unwrap();
        state.down.clear();
        state.release_all()
    };
    emit(lua, changes)
}

pub(super) fn update(lua: &Lua, button: &str, phase: &str, consumed: bool, epoch: u64) -> Result<()> {
    let change = {
        let mut state = lua.app_data_mut::<State>().unwrap();
        if phase == DEVICES.begin {
            state.press(button, consumed, epoch)
        } else if phase == DEVICES.end || phase == DEVICES.cancel {
            state.down.remove(button);
            state.release(button)
        } else {
            None
        }
    };
    emit(lua, change)
}

pub(super) fn install(lua: &Lua, cas: &Table, map: ActionMap) -> Result<()> {
    lua.set_app_data(State {
        context: map.initial.clone(),
        map,
        epoch: 0,
        down: BTreeSet::new(),
        active: BTreeMap::new(),
    });
    cas.set(
        "GetInputContext",
        lua.create_function(|lua, _: U| Ok(lua.app_data_ref::<State>().unwrap().context.clone()))?,
    )?;
    cas.set(
        "SetInputContext",
        lua.create_function(|lua, (_, name): (U, String)| {
            let changes = {
                let mut state = lua.app_data_mut::<State>().unwrap();
                if name == state.context {
                    return Ok(());
                }
                if !name.is_empty() && !state.map.contexts.contains_key(&name) {
                    return Err(Error::runtime(DEVICES.invalid_context.clone()));
                }
                let changes = state.release_all();
                state.context = name;
                changes
            };
            emit(lua, changes)
        })?,
    )?;
    cas.set(
        "SetInputBinding",
        lua.create_function(|lua, (_, context, button, action): (U, String, String, String)| {
            let change = lua.app_data_mut::<State>().unwrap()
                .rebind(&context, &button, Some(&action))?;
            emit(lua, change)
        })?,
    )?;
    cas.set(
        "RemoveInputBinding",
        lua.create_function(|lua, (_, context, button): (U, String, String)| {
            let change = lua.app_data_mut::<State>().unwrap().rebind(&context, &button, None)?;
            emit(lua, change)
        })?,
    )?;
    cas.set(
        "GetActionInputs",
        lua.create_function(|lua, (_, context, action): (U, String, String)| {
            let state = lua.app_data_ref::<State>().unwrap();
            let inputs = state
                .map
                .contexts
                .get(&context)
                .into_iter()
                .flatten()
                .filter(|(_, name)| name.as_str() == action)
                .map(|(button, _)| button.as_str());
            lua.create_sequence_from(inputs)
        })?,
    )?;
    cas.set(
        "IsActionDown",
        lua.create_function(|lua, (_, action): (U, String)| {
            Ok(lua.app_data_ref::<State>().unwrap().pressed(&action))
        })?,
    )
}

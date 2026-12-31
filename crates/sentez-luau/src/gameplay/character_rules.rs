//! Resolve editable package modules at spawn. Old places have no package folder.
use crate::instance::InstanceRef;
use mlua::{AnyUserData, FromLua, Function, Lua, Result, Table, Value};
use sentez_dom::{character::CONFIG, starters};
use sentez_types::names;

pub(super) struct Rules {
    movement: Function,
    pub life: Table,
}

pub(super) struct Controller {
    pub drive: Function,
    pub jump: Function,
    pub launch_speed: Function,
    pub air_step: Function,
}

impl Rules {
    pub fn controller(&self, lua: &Lua, feel: &Table) -> Result<Controller> {
        // Only copy scalar settings. Aliases and presets belong to the runtime.
        let preset = lua.create_table()?;
        for pair in feel.clone().pairs::<Value, Value>() {
            let (key, value) = pair?;
            if !matches!(value, Value::Table(_)) {
                preset.raw_set(key, value)?;
            }
        }
        let callbacks = self.movement.call::<Table>(preset)?;
        Ok(Controller {
            drive: callbacks.get("drive")?,
            jump: callbacks.get("jump")?,
            launch_speed: callbacks.get("launchSpeed")?,
            air_step: callbacks.get("airStep")?,
        })
    }
}

pub(super) fn load(lua: &Lua, player: &AnyUserData) -> Result<Option<Rules>> {
    let shared = player.borrow::<InstanceRef>()?.shared.clone();
    let folder = {
        let dm = shared.dm.borrow();
        if dm.metadata(&CONFIG.package_metadata) == Some(CONFIG.package_folder.as_str()) {
            let folder = dm
                .find_service(names::StarterPlayer)
                .and_then(|id| dm.find_first_child(id, &CONFIG.package_folder, false));
            if folder.is_none() {
                // A deleted package must not silently reactivate the legacy controller.
                return Ok(None);
            }
            folder
        } else {
            None
        }
    };
    let module = |name: &str, fallback: &str| -> Result<Value> {
        if let Some(parent) = folder {
            let id = shared
                .dm
                .borrow()
                .find_first_child(parent, name, false)
                .ok_or_else(|| {
                    mlua::Error::runtime(format!("{}.{name} missing", CONFIG.package_folder))
                })?;
            return crate::runtime::run_module(lua, &shared, id);
        }
        let engine = super::humanoid::engine(lua)?;
        let cached = engine.raw_get::<Value>(name)?;
        if !matches!(cached, Value::Nil) {
            return Ok(cached);
        }
        let value = lua.load(fallback).set_name(name).eval::<Value>()?;
        engine.raw_set(name, value.clone())?;
        Ok(value)
    };
    let movement = module(&CONFIG.movement_rules, starters::MOVEMENT_RULES)?;
    let life = Table::from_lua(module(&CONFIG.life_rules, starters::LIFE_RULES)?, lua)?;
    for key in ["damage", "shouldDie", "protection", "fellBelowWorld", "bind"] {
        life.get::<Function>(key)?;
    }
    Ok(Some(Rules {
        movement: Function::from_lua(movement, lua)?,
        life,
    }))
}

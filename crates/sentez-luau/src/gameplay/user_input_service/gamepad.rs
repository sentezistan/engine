//! State of the first connected gamepad, independent of action mappings.
use super::{engine, fire, service, Lua, ObjectLike, Result, Table, U};
use sentez_dom::input_actions::DEVICES;
use sentez_types::names as n;
use std::collections::BTreeSet;

#[derive(Default)]
struct Gamepad {
    connected: bool,
    buttons: BTreeSet<String>,
}

pub(super) fn button(lua: &Lua, button: &str, phase: &str) {
    let mut pad = lua.app_data_mut::<Gamepad>().unwrap();
    if phase == DEVICES.begin {
        pad.buttons.insert(button.into());
    } else if phase == DEVICES.end || phase == DEVICES.cancel {
        pad.buttons.remove(button);
    }
}

pub(super) fn release(lua: &Lua) {
    lua.app_data_mut::<Gamepad>().unwrap().buttons.clear();
}

fn controller(lua: &Lua) -> Result<U> {
    lua.globals()
        .get::<U>("Enum")?
        .get::<U>("UserInputType")?
        .get::<U>(DEVICES.controller.as_str())
}

pub(crate) fn gamepad_connection(lua: &Lua, connected: bool) -> Result<()> {
    {
        let mut state = lua.app_data_mut::<Gamepad>().unwrap();
        if state.connected == connected {
            return Ok(());
        }
        state.connected = connected;
        if !connected {
            state.buttons.clear();
        }
    }
    let owner = service(lua, n::UserInputService)?;
    engine(lua)?.call_function::<()>("set", (&owner, n::GamepadEnabled, connected))?;
    let event = if connected { n::GamepadConnected } else { n::GamepadDisconnected };
    fire(lua, &owner, event, controller(lua)?)
}

pub(super) fn install(lua: &Lua, uis: &Table) -> Result<()> {
    lua.set_app_data(Gamepad::default());
    uis.set(
        "GetConnectedGamepads",
        lua.create_function(|lua, _: U| {
            let list = lua.create_table()?;
            if lua.app_data_ref::<Gamepad>().unwrap().connected {
                list.raw_set(1, controller(lua)?)?;
            }
            Ok(list)
        })?,
    )?;
    uis.set(
        "GetGamepadConnected",
        lua.create_function(|lua, (_, pad): (U, U)| {
            let matches = pad.get::<String>(n::Name)? == DEVICES.controller;
            Ok(matches && lua.app_data_ref::<Gamepad>().unwrap().connected)
        })?,
    )?;
    uis.set(
        "IsGamepadButtonDown",
        lua.create_function(|lua, (_, pad, code): (U, U, U)| {
            let matches = pad.get::<String>(n::Name)? == DEVICES.controller;
            let key = code.get::<String>(n::Name)?;
            Ok(matches && DEVICES.buttons.contains_key(&key)
                && lua.app_data_ref::<Gamepad>().unwrap().buttons.contains(&key))
        })?,
    )?;
    Ok(())
}

//! Input state is per VM. Dispatch snapshots bindings before calling user code:
//! callbacks may unbind or replace an action while its event is in flight.
mod click_detector;
pub(crate) mod proximity_prompt;
pub(crate) use proximity_prompt::step as step_prompts;

use super::{
    humanoid::{engine, fire, service},
    instance_calls::config,
    motion::vec,
};
use crate::datatypes::{LCFrame, LRay, LVector2, LVector3};
use mlua::{
    AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef, Value, Variadic,
};
use sentez_types::{CFrame, Vector2, Vector3 as V};
use std::collections::BTreeMap;
mod context_action_service;
use context_action_service::*;
mod mouse;
use mouse::*;
mod input_actions;
mod gamepad;
mod input_object;
pub(crate) use gamepad::gamepad_connection;
pub(crate) use input_object::input_item;
#[derive(Default)]
struct Input {
    held: BTreeMap<String, Table>,
    prompts: proximity_prompt::Prompts,
    actions: Vec<Action>,
    mouse: Option<U>,
    hovered: Option<(U, U)>,
    detector_index: Option<(u64, bool)>,
    position: Vector2,
    delta: Vector2,
}
pub(crate) fn refresh_detector(
    lua: &Lua,
    dm: &std::cell::RefCell<sentez_dom::DataModel>,
    point: Option<Vector2>,
    recast: bool,
) -> Result<Option<String>> {
    use sentez_types::names as n;
    let Some(at) = point else {
        click_detector::hover(lua, None)?;
        return Ok(None);
    };
    if recast {
        let mouse = {
            let mut input = lua.app_data_mut::<Input>().unwrap();
            let dm = dm.borrow();
            let rev = dm.hierarchy_revision();
            if input.detector_index.map(|(r, _)| r) != Some(rev) {
                input.detector_index =
                    Some((rev, dm.instances().any(|i| i.class == n::ClickDetector)));
            }
            input
                .mouse
                .clone()
                .filter(|_| input.detector_index == Some((rev, true)))
        };
        if let Some(mouse) = mouse {
            update_hit(lua, &mouse, V::new(at.x, at.y, 0.))?;
            click_detector::interact(lua, &mouse, None)?;
        } else {
            click_detector::hover(lua, None)?;
        }
    }
    let hovered = lua.app_data_ref::<Input>().unwrap().hovered.clone();
    let Some((detector, _)) = hovered else {
        return Ok(None);
    };
    let id = detector.borrow::<crate::instance::InstanceRef>()?.id;
    let dm = dm.borrow();
    let icon = [n::CursorIcon, n::CursorIconContent]
        .into_iter()
        .find_map(|key| {
            let value = dm.property(id, key)?;
            value
                .as_str()
                .filter(|path| !path.is_empty())
                .map(str::to_owned)
        })
        .unwrap_or_default();
    Ok(Some(icon))
}

fn send(lua: &Lua, kind: &str, name: &str, phase: &str, pos: V) -> Result<()> {
    let Some(mouse) = lua.app_data_ref::<Input>().unwrap().mouse.clone() else {
        return Ok(());
    };
    let names = config(lua)?.get::<Table>("names")?;
    if kind == names.get::<String>("focus_input")? {
        return fire(lua, &service(lua, "UserInputService")?, "WindowFocused", ());
    }
    if kind == names.get::<String>("blur_input")? {
        let held = std::mem::take(&mut lua.app_data_mut::<Input>().unwrap().held);
        gamepad::release(lua);
        input_actions::blur(lua)?;
        reset_delta(lua);
        click_detector::hover(lua, None)?;
        proximity_prompt::cancel_all(lua)?;
        fire(
            lua,
            &service(lua, "UserInputService")?,
            "WindowFocusReleased",
            (),
        )?;
        for key in held.keys() {
            send(lua, "Keyboard", key, "End", pos)?
        }
        return Ok(());
    }
    let (item, code) = input_item(lua, kind, name, phase, pos)?;
    let gamepad = kind.starts_with("Gamepad");
    if kind == sentez_dom::input_actions::DEVICES.controller {
        gamepad::button(lua, name, phase);
    }
    let prev = {
        let mut state = lua.app_data_mut::<Input>().unwrap();
        if kind == "Keyboard" {
            match phase {
                "Begin" => {
                    state.held.insert(name.to_owned(), item.clone());
                }
                "End" => {
                    state.held.remove(name);
                }
                _ => {}
            }
        }
        if gamepad {
            Vector2::new(pos.x, pos.y)
        } else {
            std::mem::replace(&mut state.position, Vector2::new(pos.x, pos.y))
        }
    };
    item.set(
        "Delta",
        LVector3(V::new(pos.x - prev.x, pos.y - prev.y, 0.)),
    )?;
    let epoch = input_actions::epoch(lua);
    if kind != "Keyboard" && !gamepad {
        pointer(lua, &mouse, kind, phase, pos)?
    }
    let result = dispatch(lua, &item);
    let consumed = !matches!(result, Ok(false));
    let button = if kind == "Keyboard" || gamepad {
        name
    } else {
        kind
    };
    if !gamepad || kind == sentez_dom::input_actions::DEVICES.controller {
        input_actions::update(lua, button, phase, consumed, epoch)?;
    }
    result?;
    notify_input(lua, item, phase, consumed)?;
    use sentez_types::names as n;
    match (kind, phase, consumed) {
        ("MouseButton1", "Begin", false) => {
            click_detector::interact(lua, &mouse, Some(n::MouseClick))?
        }
        ("MouseButton2", "Begin", false) => {
            click_detector::interact(lua, &mouse, Some(n::RightMouseClick))?
        }
        ("MouseMovement", _, false) => click_detector::interact(lua, &mouse, None)?,
        ("MouseMovement", _, true) => click_detector::hover(lua, None)?,
        (_, "Begin", false) if kind == "Keyboard" || gamepad => {
            proximity_prompt::key_input(lua, &code, true, gamepad)?
        }
        (_, "End", _) if kind == "Keyboard" || gamepad => {
            proximity_prompt::key_input(lua, &code, false, gamepad)?
        }
        _ => {}
    }
    Ok(())
}
pub(crate) fn notify_input(lua: &Lua, item: Table, phase: &str, consumed: bool) -> Result<()> {
    let event = match phase {
        "Begin" => "InputBegan",
        "End" => "InputEnded",
        _ => "InputChanged",
    };
    fire(
        lua,
        &service(lua, "UserInputService")?,
        event,
        (item, consumed),
    )
}

/// The local player and its root position, when a character exists.
fn local_root(lua: &Lua) -> Result<Option<(U, V)>> {
    let Some(p) = service(lua, "Players")?.get::<Option<U>>("LocalPlayer")? else {
        return Ok(None);
    };
    let Some(c) = p.get::<Option<U>>("Character")? else {
        return Ok(None);
    };
    let Some(root) = c.get::<Option<U>>("PrimaryPart")? else {
        return Ok(None);
    };
    let pos = vec(&root, "Position")?;
    Ok(Some((p, pos)))
}
pub(crate) fn reset_delta(lua: &Lua) {
    if let Some(mut input) = lua.app_data_mut::<Input>() {
        input.delta = Vector2::ZERO;
    }
}

fn viewport(lua: &Lua, (w, h, dx, dy, wheel): (f32, f32, f32, f32, f32)) -> Result<()> {
    let pos = {
        let mut input = lua
            .app_data_mut::<Input>()
            .ok_or_else(|| mlua::Error::runtime("UserInputService"))?;
        input.delta = input.delta + Vector2::new(dx, dy);
        input.position
    };
    let ws = lua.globals().get::<U>("workspace")?;
    if let Some(cam) = ws.get::<Option<U>>("CurrentCamera")? {
        let size = Vector2::new(w.max(1.), h.max(1.));
        engine(lua)?.call_function::<()>("set", (&cam, "ViewportSize", LVector2(size)))?;
    }
    if wheel != 0. {
        send(
            lua,
            "MouseWheel",
            "Unknown",
            "Change",
            V::new(pos.x, pos.y, wheel),
        )?;
    }
    Ok(())
}

pub(super) fn install(
    lua: &Lua,
    native: &Table,
    e: &Table,
    actions: sentez_dom::input_actions::ActionMap,
) -> Result<()> {
    lua.set_app_data(Input::default());
    proximity_prompt::install(lua, native)?;
    let uis = lua.create_table()?;
    let cas = lua.create_table()?;
    input_actions::install(lua, &cas, actions)?;
    gamepad::install(lua, &uis)?;
    e.set("view", lua.create_function(viewport)?)?;
    uis.set(
        "GetMouseDelta",
        lua.create_function(|lua, ()| {
            Ok(LVector2(
                lua.app_data_ref::<Input>()
                    .map(|input| input.delta)
                    .unwrap_or_default(),
            ))
        })?,
    )?;
    e.set(
        "inputSetup",
        lua.create_function(|lua, ()| {
            let ws = lua.globals().get::<U>("workspace")?;
            if let Some(cam) = ws.get::<Option<U>>("CurrentCamera")? {
                let assigned = {
                    let o = cam.borrow::<crate::instance::InstanceRef>()?;
                    let dm = o.shared.dm.borrow();
                    dm.instance(o.id)
                        .is_some_and(|i| i.props.contains_key(sentez_types::names::CameraType))
                };
                if !assigned {
                    let kind = lua
                        .globals()
                        .get::<U>("Enum")?
                        .get::<U>("CameraType")?
                        .get::<U>("Custom")?;
                    cam.set("CameraType", kind)?;
                }
                let cfg = engine(lua)?
                    .get::<Table>("config")?
                    .get::<Table>("camera")?
                    .get::<Table>("play")?;
                let size = Vector2::new(cfg.get("viewport_width")?, cfg.get("viewport_height")?);
                engine(lua)?.call_function::<()>("set", (&cam, "ViewportSize", LVector2(size)))?;
            }
            let mouse = engine(lua)?.call_function::<U>("create", "PlayerMouse")?;
            lua.app_data_mut::<Input>().unwrap().mouse = Some(mouse);
            Ok(())
        })?,
    )?;
    native.get::<Table>("Player")?.set(
        "GetMouse",
        lua.create_function(|lua, ()| Ok(lua.app_data_ref::<Input>().unwrap().mouse.clone()))?,
    )?;
    uis.set(
        "IsKeyDown",
        lua.create_function(|lua, (_, key): (U, U)| {
            let name = key.get::<String>("Name")?;
            Ok(lua
                .app_data_ref::<Input>()
                .unwrap()
                .held
                .contains_key(&name))
        })?,
    )?;
    uis.set(
        "GetKeysPressed",
        lua.create_function(|lua, ()| {
            let held = lua.app_data_ref::<Input>().unwrap().held.clone();
            lua.create_sequence_from(held.into_values())
        })?,
    )?;
    uis.set(
        "GetMouseLocation",
        lua.create_function(|lua, ()| Ok(LVector2(lua.app_data_ref::<Input>().unwrap().position)))?,
    )?;
    uis.set(
        "GetFocusedTextBox",
        lua.create_function(|lua, ()| {
            lua.named_registry_value::<Value>(sentez_types::names::TextBoxFocused)
        })?,
    )?;
    let priority = e
        .get::<Table>("config")?
        .get::<Table>("player")?
        .get::<Table>("input")?
        .get::<i32>("bind_priority")?;
    cas.set(
        "BindAction",
        lua.create_function(
            move |lua, (_, name, callback, _, keys): (U, String, Function, bool, Variadic<U>)| {
                bind(lua, name, callback, priority, keys);
                Ok(())
            },
        )?,
    )?;
    cas.set(
        "BindActionAtPriority",
        lua.create_function(
            |lua,
             (_, name, callback, _, priority, keys): (
                U,
                String,
                Function,
                bool,
                i32,
                Variadic<U>,
            )| {
                bind(lua, name, callback, priority, keys);
                Ok(())
            },
        )?,
    )?;
    cas.set(
        "UnbindAction",
        lua.create_function(|lua, (_, name): (U, String)| {
            lua.app_data_mut::<Input>()
                .unwrap()
                .actions
                .retain(|a| a.name != name);
            Ok(())
        })?,
    )?;
    cas.set(
        "UnbindAllActions",
        lua.create_function(|lua, ()| {
            lua.app_data_mut::<Input>().unwrap().actions.clear();
            Ok(())
        })?,
    )?;
    native.set("UserInputService", uis)?;
    native.set("ContextActionService", cas)?;
    e.set(
        "input",
        lua.create_function(
            |lua, (kind, name, phase, x, y, z): (String, String, String, f32, f32, f32)| {
                send(lua, &kind, &name, &phase, V::new(x, y, z))
            },
        )?,
    )?;
    e.set(
        "cursor",
        lua.create_function(|lua, ()| {
            let service = service(lua, "UserInputService")?;
            Ok((
                service.get::<bool>("MouseIconEnabled")?,
                service.get::<U>("MouseBehavior")?.get::<String>("Name")?,
            ))
        })?,
    )
}

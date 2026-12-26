//! Input state is per VM. Dispatch snapshots bindings before calling user code:
//! callbacks may unbind or replace an action while its event is in flight.
use super::{
    avatar::{children, config, find},
    humanoid::{engine, fire, service},
    motion::vec,
};
use crate::datatypes::{LCFrame, LRay, LVector2, LVector3};
use mlua::{
    AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef, Value, Variadic,
};
use sentez_types::{CFrame, Vector2, Vector3 as V};
use std::collections::BTreeMap;
#[derive(Clone)]
struct Action {
    name: String,
    callback: Function,
    priority: i32,
    inputs: Vec<Value>,
}
#[derive(Default)]
struct Input {
    held: BTreeMap<String, Table>,
    actions: Vec<Action>,
    mouse: Option<U>,
    position: Vector2,
    delta: Vector2,
}
fn bind(lua: &Lua, name: String, callback: Function, priority: i32, inputs: Variadic<U>) {
    let mut state = lua.app_data_mut::<Input>().unwrap();
    state.actions.retain(|a| a.name != name);
    state.actions.push(Action {
        name,
        callback,
        priority,
        inputs: inputs.into_iter().map(Value::UserData).collect(),
    })
}
fn dispatch(lua: &Lua, item: &Table) -> Result<bool> {
    let key = item.get::<Value>("KeyCode")?;
    let kind = item.get::<Value>("UserInputType")?;
    let phase = item.get::<U>("UserInputState")?;
    let mut actions = lua.app_data_ref::<Input>().unwrap().actions.clone();
    actions.reverse();
    actions.sort_by_key(|a| std::cmp::Reverse(a.priority));
    let pass = lua
        .globals()
        .get::<U>("Enum")?
        .get::<U>("ContextActionResult")?
        .get::<Value>("Pass")?;
    for a in actions {
        for input in &a.inputs {
            if input.equals(&key)? || input.equals(&kind)? {
                let result = a.callback.call::<Value>((a.name, &phase, item))?;
                if !result.equals(&pass)? {
                    return Ok(true);
                }
                break;
            }
        }
    }
    Ok(false)
}
fn interact(lua: &Lua, kind: &str, code: &U, mouse: &U) -> Result<()> {
    let p = service(lua, "Players")?.get::<U>("LocalPlayer")?;
    let Some(c) = p.get::<Option<U>>("Character")? else {
        return Ok(());
    };
    let Some(root) = c.get::<Option<U>>("PrimaryPart")? else {
        return Ok(());
    };
    let pos = vec(&root, "Position")?;
    if kind == "MouseButton1" {
        if let Some(target) = mouse.get::<Option<U>>("Target")? {
            if let Some(d) = find(&target, "ClickDetector")? {
                let hit = mouse.get::<UserDataRef<LCFrame>>("Hit")?.0.position;
                if (pos - hit).magnitude() <= d.get("MaxActivationDistance")? {
                    fire(lua, &d, "MouseClick", p)?
                }
            }
        }
    } else if kind == "Keyboard" {
        for prompt in children(&lua.globals().get::<U>("workspace")?, true)? {
            if prompt.call_method::<bool>("IsA", "ProximityPrompt")?
                && prompt.get::<bool>("Enabled")?
                && prompt
                    .get::<Value>("KeyboardKeyCode")?
                    .equals(&Value::UserData(code.clone()))?
            {
                let part = prompt.get::<U>("Parent")?;
                if part.call_method::<bool>("IsA", "BasePart")?
                    && (vec(&part, "Position")? - pos).magnitude()
                        <= prompt.get("MaxActivationDistance")?
                {
                    fire(lua, &prompt, "Triggered", p)?;
                    break;
                }
            }
        }
    }
    Ok(())
}
fn pointer(lua: &Lua, mouse: &U, kind: &str, phase: &str, pos: V) -> Result<()> {
    let cfg = config(lua)?.get::<Table>("input")?;
    let e = engine(lua)?;
    e.call_function::<()>("set", (mouse, "X", pos.x.floor()))?;
    e.call_function::<()>("set", (mouse, "Y", pos.y.floor()))?;
    let ws = lua.globals().get::<U>("workspace")?;
    if let Some(cam) = ws.get::<Option<U>>("CurrentCamera")? {
        let ray = cam
            .call_method::<UserDataRef<LRay>>("ViewportPointToRay", (pos.x, pos.y))?
            .0;
        let world = ws.borrow::<crate::instance::InstanceRef>()?;
        let shared = &world.shared;
        let mut params = sentez_physics::default_params(&shared.physics.borrow());
        if let Some(character) = service(lua, "Players")?
            .get::<U>("LocalPlayer")?
            .get::<Option<U>>("Character")?
        {
            let id = character.borrow::<crate::instance::InstanceRef>()?.id;
            params.filter.extend(shared.dm.borrow().descendants(id));
        }
        let d = ray.direction * cfg.get::<f32>("mouse_ray_length")?;
        let hit = shared.physics.borrow_mut().raycast(
            &mut shared.dm.borrow_mut(),
            ray.origin,
            d,
            &params,
        );
        let (point, target) = match hit {
            Some(hit) => (
                hit.position,
                crate::instance::instance_to_lua(lua, shared, hit.part)?,
            ),
            None => (ray.origin + d, Value::Nil),
        };
        e.call_function::<()>("set", (mouse, "Hit", LCFrame(CFrame::from_position(point))))?;
        e.call_function::<()>("set", (mouse, "Target", target))?;
    }
    let event = match kind {
        "MouseMovement" => "Move".into(),
        "MouseWheel" => if pos.z > 0. {
            "WheelForward"
        } else {
            "WheelBackward"
        }
        .into(),
        _ => {
            let skip = cfg
                .get::<usize>("mouse_button_prefix_length")?
                .saturating_sub(1);
            let button = kind.get(skip..).unwrap_or(kind);
            let suffix = if phase == "Begin" { "Down" } else { "Up" };
            format!("{button}{suffix}")
        }
    };
    fire(lua, mouse, &event, ())
}
pub(crate) fn input_item(
    lua: &Lua,
    kind: &str,
    name: &str,
    phase: &str,
    pos: V,
) -> Result<(Table, U)> {
    let enums = lua.globals().get::<U>("Enum")?;
    let keys = enums.get::<U>("KeyCode")?;
    let code = keys.get::<U>(name).or_else(|_| keys.get::<U>("None"))?;
    let item = lua.create_table()?;
    item.set("KeyCode", &code)?;
    item.set(
        "UserInputType",
        enums.get::<U>("UserInputType")?.get::<U>(kind)?,
    )?;
    item.set(
        "UserInputState",
        enums.get::<U>("UserInputState")?.get::<U>(phase)?,
    )?;
    item.set("Position", LVector3(pos))?;
    Ok((item, code))
}
fn send(lua: &Lua, kind: &str, name: &str, phase: &str, pos: V) -> Result<()> {
    let Some(mouse) = lua.app_data_ref::<Input>().unwrap().mouse.clone() else {
        return Ok(());
    };
    if kind
        == config(lua)?
            .get::<Table>("names")?
            .get::<String>("blur_input")?
    {
        let held = std::mem::take(&mut lua.app_data_mut::<Input>().unwrap().held);
        reset_delta(lua);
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
        std::mem::replace(&mut state.position, Vector2::new(pos.x, pos.y))
    };
    item.set(
        "Delta",
        LVector3(V::new(pos.x - prev.x, pos.y - prev.y, 0.)),
    )?;
    if kind != "Keyboard" {
        pointer(lua, &mouse, kind, phase, pos)?
    }
    let consumed = dispatch(lua, &item)?;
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
    )?;
    if !consumed && phase == "Begin" {
        interact(lua, kind, &code, &mouse)?
    }
    Ok(())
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

pub(super) fn install(lua: &Lua, native: &Table, e: &Table) -> Result<()> {
    lua.set_app_data(Input::default());
    let uis = lua.create_table()?;
    let cas = lua.create_table()?;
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
        lua.create_function(|_, ()| Ok(Value::Nil))?,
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

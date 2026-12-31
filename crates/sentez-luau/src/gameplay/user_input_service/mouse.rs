//! `Mouse`: position, ray hit and target.

use super::*;

pub(super) fn update_hit(lua: &Lua, mouse: &U, pos: V) -> Result<()> {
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
    Ok(())
}

pub(super) fn pointer(lua: &Lua, mouse: &U, kind: &str, phase: &str, pos: V) -> Result<()> {
    update_hit(lua, mouse, pos)?;
    let event = match kind {
        "MouseMovement" => "Move".into(),
        "MouseWheel" => if pos.z > 0. {
            "WheelForward"
        } else {
            "WheelBackward"
        }
        .into(),
        _ => {
            let cfg = config(lua)?.get::<Table>("input")?;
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

//! Luau boundary for horizontal capsule sweeps. No character or gameplay state is required.
use super::{ret, vec3, InstanceRef, R};
use crate::datatypes::{LRaycastParams, LRaycastResult, LVector3};
use mlua::{Error, Lua, MultiValue, Table, Value};
use sentez_physics::kinematic::CapsuleMotor;
use sentez_types::text;

pub(super) const NAME: &str = "SweepCapsule";

fn settings(table: &Table) -> mlua::Result<(CapsuleMotor, f32)> {
    let read = |key: &str, optional: bool| -> mlua::Result<f32> {
        let value = table.raw_get::<Value>(key)?;
        if optional && matches!(value, Value::Nil) {
            return Ok(0.);
        }
        crate::datatypes::num(&value)
            .map(|v| v as f32)
            .filter(|v| v.is_finite() && *v >= 0.)
            .ok_or_else(|| Error::runtime(text::fill("sweep_capsule.setting", &[&key])))
    };
    let width = read("width", false)?;
    let height = read("height", false)?;
    let slope = read("maxSlopeAngle", false)?.to_radians();
    if width <= 0. || height < width {
        return Err(Error::runtime(text::get("sweep_capsule.size")));
    }
    if slope > std::f32::consts::FRAC_PI_2 {
        return Err(Error::runtime(text::get("sweep_capsule.slope")));
    }
    let motor = CapsuleMotor {
        width,
        height,
        clearance: read("clearance", false)?,
        skin: read("skin", true)?,
        snap: read("snap", true)?,
        step_height: read("stepHeight", true)?,
        min_normal_y: slope.cos().max(0.),
    };
    Ok((motor, read("descent", true)?))
}

pub(super) fn query(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let origin = vec3(&args, 0, NAME)?;
    let delta = vec3(&args, 1, NAME)?;
    if !origin.to_glam().is_finite() || !delta.magnitude().is_finite() || delta.y != 0. {
        return Err(Error::runtime(text::get("sweep_capsule.vector")));
    }
    let mut tail = args.iter().skip(2);
    let Some(Value::Table(options)) = tail.next() else {
        return Err(Error::runtime(text::get("sweep_capsule.table")));
    };
    let (motor, descent) = settings(options)?;
    let shared = &this.shared;
    let filter = match tail.next() {
        None | Some(Value::Nil) => sentez_physics::default_params(&shared.physics.borrow()),
        Some(Value::UserData(params)) => params.borrow::<LRaycastParams>()?.0.to_query(),
        _ => return Err(Error::runtime(text::get("sweep_capsule.filter"))),
    };
    let movement = motor.sweep(
        &mut shared.physics.borrow_mut(),
        &mut shared.dm.borrow_mut(),
        &filter,
        origin,
        delta,
        descent,
    );
    let floor = movement.floor.map(|hit| LRaycastResult {
        shared: shared.clone(),
        hit,
    });
    ret(lua, (LVector3(movement.displacement), floor))
}

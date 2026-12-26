//! `Workspace`: jump maths, awake parts and server time.

use super::arguments::*;
use super::{ret, Registry};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
type R = mlua::Result<MultiValue>;

fn jump_power(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let h = number(&args, 0, "CalculateJumpPower")?;
    ret(lua, (2.0 * gravity(this) * h).sqrt())
}

fn jump_height(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let p = number(&args, 0, "CalculateJumpHeight")?;
    ret(lua, p * p / (2.0 * gravity(this)))
}

fn jump_distance(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let speed = number(&args, 0, "CalculateJumpDistance")?;
    let power = number(&args, 1, "CalculateJumpDistance")?;
    ret(lua, speed * 2.0 * power / gravity(this))
}

fn gravity(this: &InstanceRef) -> f32 {
    this.shared
        .dm
        .borrow()
        .property(this.id, sentez_types::names::Gravity)
        .and_then(|v| v.as_f64())
        .unwrap_or(196.2) as f32
}

fn awake_parts(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().awake_parts() as i64)
}

fn server_time(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.time.get())
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpPower",
        jump_power,
    );
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpHeight",
        jump_height,
    );
    r.method(
        sentez_types::names::Workspace,
        "CalculateJumpDistance",
        jump_distance,
    );
    r.method(
        sentez_types::names::Workspace,
        "GetNumAwakeParts",
        awake_parts,
    );
    r.method(
        sentez_types::names::Workspace,
        "GetServerTimeNow",
        server_time,
    );
}

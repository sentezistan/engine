//! `WorldRoot`: spatial queries, bulk moves and manual stepping.

mod sweep_capsule;

use super::arguments::*;
use super::{ret, Registry};
use crate::datatypes::LRaycastResult;
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue, Value};
use sentez_physics::RayHit;
use sentez_types::{CFrame, Variant};
type R = mlua::Result<MultiValue>;

fn hit_result(lua: &Lua, this: &InstanceRef, hit: Option<RayHit>) -> R {
    match hit {
        Some(hit) => ret(
            lua,
            LRaycastResult {
                shared: this.shared.clone(),
                hit,
            },
        ),
        None => ret(lua, Value::Nil),
    }
}

fn raycast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let origin = vec3(&args, 0, "Raycast")?;
    let dir = vec3(&args, 1, "Raycast")?;
    let q = query_params(&this.shared, &args, 2)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .raycast(&mut dm, origin, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn blockcast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let at = cframe(&args, 0, "Blockcast")?;
    let size = vec3(&args, 1, "Blockcast")?;
    let dir = vec3(&args, 2, "Blockcast")?;
    let q = query_params(&this.shared, &args, 3)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .blockcast(&mut dm, at, size, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn spherecast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let pos = vec3(&args, 0, "Spherecast")?;
    let radius = number(&args, 1, "Spherecast")?;
    let dir = vec3(&args, 2, "Spherecast")?;
    let q = query_params(&this.shared, &args, 3)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .spherecast(&mut dm, pos, radius, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn shapecast(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let part = instance(&args, 0, "Shapecast")?;
    let dir = vec3(&args, 1, "Shapecast")?;
    let q = query_params(&this.shared, &args, 2)?;
    let hit = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .shapecast(&mut dm, part, dir, &q)
    };
    hit_result(lua, this, hit)
}

fn parts_in_box(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let at = cframe(&args, 0, "GetPartBoundsInBox")?;
    let size = vec3(&args, 1, "GetPartBoundsInBox")?;
    let q = query_params(&this.shared, &args, 2)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_box(&mut dm, at, size, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn parts_in_radius(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let pos = vec3(&args, 0, "GetPartBoundsInRadius")?;
    let radius = number(&args, 1, "GetPartBoundsInRadius")?;
    let q = query_params(&this.shared, &args, 2)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_radius(&mut dm, pos, radius, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn parts_in_part(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let part = instance(&args, 0, "GetPartsInPart")?;
    let q = query_params(&this.shared, &args, 1)?;
    let ids = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_in_part(&mut dm, part, &q)
    };
    ret(lua, instance_table(lua, &this.shared, &ids)?)
}

fn are_parts_touching_others(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let list = instance_list(&args, 0, "ArePartsTouchingOthers")?;
    let ignored = opt_number(&args, 1, "ArePartsTouchingOthers", 0.1)?;
    let touching = {
        let mut dm = this.shared.dm.borrow_mut();
        this.shared
            .physics
            .borrow_mut()
            .parts_touching_others(&mut dm, &list, ignored)
    };
    ret(lua, touching)
}

fn bulk_move_to(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let parts = instance_list(&args, 0, "BulkMoveTo")?;
    let cframes: Vec<CFrame> = match args.get(1) {
        Some(Value::Table(t)) => t
            .clone()
            .sequence_values::<mlua::UserDataRef<crate::datatypes::LCFrame>>()
            .map(|c| Ok(c?.0))
            .collect::<mlua::Result<_>>()?,
        _ => {
            return Err(mlua::Error::runtime(sentez_types::text::get(
                "luau_physics_world.invalid_argument_to_bulkmoveto",
            )))
        }
    };
    if parts.len() != cframes.len() {
        return Err(mlua::Error::runtime(sentez_types::text::get(
            "luau_physics_world.bulkmoveto_the_part_list",
        )));
    }
    let mut dm = this.shared.dm.borrow_mut();
    for (id, cf) in parts.into_iter().zip(cframes) {
        dm.set_property(id, sentez_types::names::CFrame, Variant::CFrame(cf))
            .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    }
    ret(lua, ())
}

fn step_physics(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let dt = number(&args, 0, "StepPhysics")? as f64;
    crate::physics_step::advance(lua, &this.shared, dt);
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    for (name, f) in [
        ("Raycast", raycast as super::MethodFn),
        ("Blockcast", blockcast as super::MethodFn),
        ("Spherecast", spherecast as super::MethodFn),
        (sweep_capsule::NAME, sweep_capsule::query as super::MethodFn),
        ("Shapecast", shapecast as super::MethodFn),
        ("GetPartBoundsInBox", parts_in_box as super::MethodFn),
        ("GetPartBoundsInRadius", parts_in_radius as super::MethodFn),
        ("GetPartsInPart", parts_in_part as super::MethodFn),
        (
            "ArePartsTouchingOthers",
            are_parts_touching_others as super::MethodFn,
        ),
        ("BulkMoveTo", bulk_move_to as super::MethodFn),
        ("StepPhysics", step_physics as super::MethodFn),
    ] {
        r.method(sentez_types::names::WorldRoot, name, f);
    }
}

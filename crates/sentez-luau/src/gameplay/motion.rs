//! Fixed-step Humanoid adapter. Gameplay rules choose speeds and jump timing.
use super::character_rules::{Controller, Rules};
use super::humanoid::*;
use crate::{
    datatypes::{LCFrame, LVector3},
    instance::{instance_to_lua, InstanceRef},
};
use mlua::{AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef};
use sentez_physics::{kinematic::CapsuleMotor, QueryParams};
use sentez_types::{names, CFrame, InstanceId, Vector3 as V};
const UP: V = V::Y_AXIS;
pub(super) fn vec(o: &U, k: &str) -> Result<V> {
    Ok(o.get::<UserDataRef<LVector3>>(k)?.0)
}
pub(super) fn frame(o: &U) -> Result<CFrame> {
    Ok(o.get::<UserDataRef<LCFrame>>("CFrame")?.0)
}
#[derive(Default)]
struct Motion {
    acc: f64,
    vel: V,
    vertical: f64,
    grounded: bool,
    floor: Option<InstanceId>,
}
struct Body {
    h: U,
    c: U,
    ws: U,
    f: Table,
    q: QueryParams,
    controller: Controller,
    life: Table,
}
impl Body {
    fn publish_floor(&self, floor: Option<InstanceId>) -> Result<()> {
        let owner = self.h.borrow::<InstanceRef>()?;
        let mut dm = owner.shared.dm.borrow_mut();
        let material = floor
            .and_then(|part| dm.property(part, names::Material))
            .or_else(|| dm.db().default_value(names::Humanoid, names::FloorMaterial));
        if let Some(value) = material {
            if dm.property(owner.id, names::FloorMaterial).as_ref() != Some(&value) {
                dm.set_runtime_property(owner.id, names::FloorMaterial, value)
                    .map_err(mlua::Error::external)?;
            }
        }
        Ok(())
    }

    fn advance(&self, lua: &Lua, m: &mut Motion, dt: f64) -> Result<()> {
        let Self { h, c, ws, f, q, .. } = self;
        let Some(root) = c.get::<Option<U>>("PrimaryPart")? else {
            return Ok(());
        };
        if !h.get::<bool>(names::EvaluateStateMachine)? || root.get::<bool>(names::Anchored)? {
            return Ok(());
        }
        let owner = c.borrow::<InstanceRef>()?;
        let shared = &owner.shared;
        let n = |key: &str| f.get::<f64>(key);
        let a = |key: &str| f.get::<f32>(key);
        let pos = vec(&root, "Position")?;
        let record = record(lua, h)?;
        if matches!(record.borrow().state.as_str(), "Physics" | "Dead") {
            return Ok(());
        }
        let goal = record.borrow_mut().goal.take();
        if let Some(mut goal) = goal {
            let point = match &goal.part {
                Some(p) => frame(p)?.point_to_world(goal.point),
                None => goal.point,
            };
            let delta = flat(point - pos);
            goal.remaining -= dt;
            let reached = delta.magnitude() < a("move_to_radius")?;
            if reached || goal.remaining <= 0. {
                direction(lua, h, V::ZERO)?;
                fire(lua, h, "MoveToFinished", reached)?
            } else {
                direction(lua, h, delta.unit())?;
                record.borrow_mut().goal = Some(goal)
            }
        }
        let sit = h.get::<bool>("Sit")?;
        let stand = h.get::<bool>("PlatformStand")?;
        let idle = sit || stand;
        let pressed = h.get::<bool>("Jump")?;
        if pressed {
            h.set("Jump", false)?
        }
        let direction = vec(h, "MoveDirection")?;
        let walk_speed = h.get::<f64>("WalkSpeed")?;
        let moving = direction.magnitude() > 0.;
        let inputs = (m.grounded, moving, idle, walk_speed);
        let (speed, rate): (f64, f64) = self.controller.drive.call(inputs)?;
        let want = direction * speed as f32;
        let diff = want - m.vel;
        let limit = (rate * dt) as f32;
        m.vel = if rate <= 0. || diff.magnitude() <= limit {
            want
        } else {
            m.vel + diff.unit() * limit
        };
        let motor = CapsuleMotor {
            width: a("capsule_width")?,
            height: a("capsule_height")?,
            clearance: h.get::<f32>("HipHeight")? + vec(&root, "Size")?.y / 2.,
            skin: a("wall_skin")?,
            snap: a("ground_snap")?,
            step_height: a("step_height")?,
            min_normal_y: h.get::<f64>("MaxSlopeAngle")?.to_radians().cos() as f32,
        };
        let requested = m.vel * dt as f32;
        let movement = motor.sweep(
            &mut shared.physics.borrow_mut(),
            &mut shared.dm.borrow_mut(),
            q,
            pos,
            requested,
            (-m.vertical * dt) as f32,
        );
        let offset = movement.displacement;
        if offset != requested {
            m.vel = offset / dt as f32;
        }
        let mut next = pos + offset;
        let gravity = ws.get::<f64>("Gravity")?;
        let state = record.borrow().state.clone();
        let floor = movement.floor.filter(|_| m.vertical <= 0.);
        let recovering = matches!(
            state.as_str(),
            "PlatformStanding" | "Seated" | names::FallingDown | names::Ragdoll
        );
        let enabled = !record.borrow().disabled.contains(names::Jumping);
        let wants = self.controller.jump.call::<bool>((
            dt,
            floor.is_some(),
            pressed,
            state == names::Jumping,
            enabled,
            idle || (floor.is_some() && recovering),
            m.vertical,
            state == "Freefall",
        ))?;
        let launch = |m: &mut Motion| -> Result<()> {
            m.vertical = self.controller.launch_speed.call((h, gravity))?;
            m.grounded = false;
            m.floor = None;
            self.publish_floor(None)?;
            change(lua, h, "Jumping")
        };
        if let Some(floor) = floor {
            m.grounded = true;
            next.y = floor.position.y + motor.clearance;
            m.vertical = 0.;
            self.publish_floor(Some(floor.part))?;
            if m.floor != Some(floor.part) {
                m.floor = Some(floor.part);
                if let mlua::Value::UserData(part) = instance_to_lua(lua, shared, floor.part)? {
                    fire(lua, &part, "Touched", &root)?;
                    fire(lua, &root, "Touched", part)?
                }
            }
            if stand {
                change(lua, h, "PlatformStanding")?
            } else if sit {
                change(lua, h, "Seated")?
            } else if recovering {
                change(lua, h, "GettingUp")?
            } else if wants {
                launch(m)?
            } else if state == "Freefall" {
                change(lua, h, "Landed")?
            } else {
                change(lua, h, "Running")?
            }
        } else {
            m.grounded = false;
            if m.floor.take().is_some() {
                self.publish_floor(None)?;
            }
            if wants {
                launch(m)?
            } else if !matches!(state.as_str(), "Climbing" | "Swimming") {
                change(lua, h, "Freefall")?
            }
        }
        if !m.grounded || m.vertical > 0. {
            let climbing = matches!(state.as_str(), "Climbing" | "Swimming");
            let inputs = (dt, m.vertical, gravity, speed, climbing);
            let (mut dy, velocity): (f64, f64) = self.controller.air_step.call(inputs)?;
            m.vertical = velocity;
            if dy > 0. {
                let probe = UP * (a("ceiling_probe")? + dy as f32);
                let ceiling = shared.physics.borrow_mut().raycast(
                    &mut shared.dm.borrow_mut(),
                    next,
                    probe,
                    q,
                );
                if ceiling.is_some() {
                    dy = 0.;
                    m.vertical = 0.
                }
            }
            next.y += dy as f32;
        }
        let mut cf = frame(&root)?;
        cf.position = next;
        let turn = h.get::<bool>("AutoRotate")?
            && f.get::<bool>("orient_to_movement")?
            && offset.magnitude() > a("turn_min_offset")?;
        if turn {
            let target = CFrame::look_at(next, next + offset, UP);
            let rate = n("rotation_rate")?;
            cf = if rate <= 0. {
                target
            } else {
                LCFrame(cf)
                    .lerp(&LCFrame(target), (1. - (-rate * dt).exp()) as f32)
                    .0
            }
        }
        if turn || (next - pos).magnitude() > a("move_epsilon")? {
            c.call_method::<()>("PivotTo", LCFrame(cf))?
        }
        if next.y < ws.get::<f32>("FallenPartsDestroyHeight")? {
            self.life.call_function::<()>("fellBelowWorld", h)?
        }
        Ok(())
    }
}
pub(super) fn start(lua: &Lua, h: U, c: U, rules: Rules) -> Result<Function> {
    let e = engine(lua)?;
    let f = e.get::<Table>("feel")?;
    let chosen = service(lua, "StarterPlayer")?
        .call_method::<Option<String>>("GetAttribute", f.get::<String>("preset_attribute")?)?;
    e.call_function::<()>("applyFeel", chosen.unwrap_or(f.get("default_preset")?))?;
    let id = h.borrow::<InstanceRef>()?.id;
    let mut q = sentez_physics::default_params(&h.borrow::<InstanceRef>()?.shared.physics.borrow());
    q.respect_can_collide = true;
    for item in c
        .call_method::<Table>("GetDescendants", ())?
        .sequence_values::<U>()
    {
        let part = item?;
        if part.call_method::<bool>("IsA", "BasePart")? {
            q.filter.insert(part.borrow::<InstanceRef>()?.id);
        }
    }
    let model = c.borrow::<InstanceRef>()?.id;
    let shared = c.borrow::<InstanceRef>()?.shared.clone();
    let body = Body {
        controller: rules.controller(lua, &f)?,
        life: rules.life,
        h,
        c,
        ws: lua.globals().get("workspace")?,
        q,
        f: f.clone(),
    };
    let mut m = Motion::default();
    let tick = lua.create_function_mut(move |lua, dt: f64| {
        m.acc = (m.acc + dt).min(f.get("max_frame_time")?);
        let step = f.get::<f64>("fixed_step")?;
        while step > 0. && m.acc >= step - f.get::<f64>("step_epsilon")? {
            m.acc -= step;
            body.advance(lua, &mut m, step)?;
        }
        Ok(())
    })?;
    let signal =
        service(lua, "RunService")?.get::<UserDataRef<crate::signals::LSignal>>("PreSimulation")?;
    let conn = crate::signals::connect(lua, &signal, tick, false)?;
    shared.physics.borrow_mut().set_controlled(model, true);
    lua.create_function(move |lua, ()| {
        shared.physics.borrow_mut().set_controlled(model, false);
        forget(lua, id);
        conn.call_method::<()>("Disconnect", ())
    })
}

//! Fixed-step controller. Speed is `WalkSpeed` and facing `AutoRotate`; scripts own both.
use super::humanoid::*;
use crate::{
    datatypes::{LCFrame, LVector3},
    instance::{instance_to_lua, InstanceRef},
};
use mlua::{AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef};
use sentez_physics::QueryParams;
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
    buffer: f64,
    air: f64,
    recover: f64,
    jumped: bool,
}
struct Body {
    h: U,
    c: U,
    ws: U,
    f: Table,
    q: QueryParams,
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
        if !h.get::<bool>(names::EvaluateStateMachine)?
            || h.get::<f64>("Health")? <= 0.
            || root.get::<bool>(names::Anchored)?
        {
            return Ok(());
        }
        let owner = c.borrow::<InstanceRef>()?;
        let shared = &owner.shared;
        let n = |key: &str| f.get::<f64>(key);
        let a = |key: &str| f.get::<f32>(key);
        let pos = vec(&root, "Position")?;
        let record = record(lua, h)?;
        if record.borrow().state == "Physics" {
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
            m.buffer = n("jump_buffer")?;
            h.set("Jump", false)?
        }
        let speed = if idle {
            0.
        } else {
            h.get::<f64>("WalkSpeed")?
                * if m.recover > 0. {
                    n("landing_speed_scale")?
                } else {
                    1.
                }
        };
        let capsule = a("capsule_height")?;
        let want = vec(h, "MoveDirection")? * speed as f32;
        let rate = match (m.grounded, want.magnitude() > 0.) {
            (true, true) => n("ground_accel")?,
            (true, false) => n("ground_decel")? + n("ground_friction")?,
            (false, true) => n("air_accel")?,
            _ => n("air_decel")?,
        };
        let diff = want - m.vel;
        let limit = (rate * dt) as f32;
        m.vel = if rate <= 0. || diff.magnitude() <= limit {
            want
        } else {
            m.vel + diff.unit() * limit
        };
        let mut offset = m.vel * dt as f32;
        let height = h.get::<f32>("HipHeight")? + vec(&root, "Size")?.y / 2.;
        let slope = h.get::<f64>("MaxSlopeAngle")?.to_radians().cos() as f32;
        if offset.magnitude() > 0. {
            let wall = shared.physics.borrow_mut().capsulecast(
                &mut shared.dm.borrow_mut(),
                pos,
                a("capsule_width")?,
                capsule,
                offset,
                q,
            );
            if let Some(w) = wall.filter(|w| w.normal.y < slope) {
                offset = offset.unit() * (w.distance - a("wall_skin")?).max(0.);
                m.vel = offset / dt as f32
            }
        }
        let mut next = pos + offset;
        let snap = a("ground_snap")?;
        let ray = |p, d| {
            shared
                .physics
                .borrow_mut()
                .raycast(&mut shared.dm.borrow_mut(), p, d, q)
        };
        let mut floor = ray(
            next,
            -UP * (height + snap + (-m.vertical * dt).max(0.) as f32),
        );
        let step_height = a("step_height")?;
        if floor.is_some_and(|b| b.normal.y < slope || height - b.distance > step_height) {
            next = pos;
            m.vel = V::ZERO;
            floor = ray(pos, -UP * (height + snap)).filter(|b| b.normal.y >= slope)
        }
        let gravity = ws.get::<f64>("Gravity")?;
        let state = record.borrow().state.clone();
        let wants = (pressed || m.buffer > 0. || state == "Jumping")
            && !record.borrow().disabled.contains("Jumping");
        let launch = |m: &mut Motion| -> Result<()> {
            m.vertical = if h.get::<bool>("UseJumpPower")? {
                h.get::<f64>("JumpPower")? * n("jump_velocity_scale")?
            } else {
                (2. * gravity * h.get::<f64>("JumpHeight")?).sqrt()
            };
            m.buffer = 0.;
            m.jumped = true;
            m.grounded = false;
            m.floor = None;
            self.publish_floor(None)?;
            change(lua, h, "Jumping")
        };
        if let Some(floor) = floor.filter(|_| m.vertical <= 0.) {
            m.grounded = true;
            next.y = floor.position.y + height;
            m.vertical = 0.;
            m.jumped = false;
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
            } else if matches!(
                state.as_str(),
                "PlatformStanding"
                    | "Seated"
                    | sentez_types::names::FallingDown
                    | sentez_types::names::Ragdoll
            ) {
                change(lua, h, "GettingUp")?
            } else if wants {
                launch(m)?
            } else if state == "Freefall" {
                m.recover = if m.air > n("coyote_time")? {
                    n("landing_recovery")?
                } else {
                    0.
                };
                change(lua, h, "Landed")?
            } else {
                change(lua, h, "Running")?
            }
            m.air = 0.;
        } else {
            m.grounded = false;
            if m.floor.take().is_some() {
                self.publish_floor(None)?;
            }
            m.air += dt;
            if wants && !idle && !m.jumped && m.vertical <= 0. && m.air <= n("coyote_time")? {
                launch(m)?
            } else if !matches!(state.as_str(), "Climbing" | "Swimming") {
                change(lua, h, "Freefall")?
            }
        }
        if !pressed {
            m.buffer = (m.buffer - dt).max(0.)
        }
        m.recover = (m.recover - dt).max(0.);
        if !m.grounded || m.vertical > 0. {
            let mut dy = m.vertical * dt - gravity * dt * dt / 2.;
            m.vertical -= gravity * dt;
            let cap = n("max_fall_speed")?;
            if cap > 0. {
                m.vertical = m.vertical.max(-cap)
            }
            if matches!(state.as_str(), "Climbing" | "Swimming") {
                dy = speed * dt * n("climb_speed_scale")?;
                m.vertical = 0.
            }
            if dy > 0. && ray(next, UP * (a("ceiling_probe")? + dy as f32)).is_some() {
                dy = 0.;
                m.vertical = 0.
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
            h.set("Health", 0)?
        }
        Ok(())
    }
}
pub(super) fn start(lua: &Lua, (h, c): (U, U)) -> Result<Function> {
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
        h,
        c,
        ws: lua.globals().get("workspace")?,
        q,
        f: f.clone(),
    };
    let mut m = Motion {
        jumped: true,
        ..Motion::default()
    };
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

//! Native Humanoid commands. Never hold a record borrow across signal delivery.
use crate::{
    datatypes::{LCFrame, LVector3},
    instance::InstanceRef,
    signals,
};
use mlua::{AnyUserData as U, IntoLuaMulti, Lua, ObjectLike, Result, Table, UserDataRef};
use sentez_types::{InstanceId, Vector3 as V};
use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    rc::Rc,
};

pub(super) struct Goal {
    pub point: V,
    pub part: Option<U>,
    pub remaining: f64,
}
pub(super) struct Record {
    pub state: String,
    pub disabled: HashSet<String>,
    pub goal: Option<Goal>,
    hp: f64,
}
type Handle = Rc<RefCell<Record>>;
type Records = HashMap<InstanceId, Handle>;
pub(super) fn record(lua: &Lua, h: &U) -> Result<Handle> {
    let id = h.borrow::<InstanceRef>()?.id;
    if let Some(r) = lua.app_data_ref::<Records>().unwrap().get(&id) {
        return Ok(r.clone());
    }
    let r = Rc::new(RefCell::new(Record {
        state: "Running".into(),
        disabled: HashSet::new(),
        goal: None,
        hp: h.get("Health")?,
    }));
    lua.app_data_mut::<Records>().unwrap().insert(id, r.clone());
    Ok(r)
}
pub(crate) fn forget(lua: &Lua, id: InstanceId) {
    lua.app_data_mut::<Records>().unwrap().remove(&id);
}
pub(super) fn fire(lua: &Lua, o: &U, name: &str, args: impl IntoLuaMulti) -> Result<()> {
    let i = o.borrow::<InstanceRef>()?;
    signals::fire(lua, &i.shared, i.id, name, args.into_lua_multi(lua)?);
    Ok(())
}
pub(super) fn service(lua: &Lua, name: &str) -> Result<U> {
    lua.globals()
        .get::<U>("game")?
        .call_method("GetService", name)
}
pub(super) fn engine(lua: &Lua) -> Result<Table> {
    lua.named_registry_value("gameplay")
}
fn state(lua: &Lua, name: &str) -> Result<U> {
    lua.globals()
        .get::<U>("Enum")?
        .get::<U>("HumanoidStateType")?
        .get(name)
}
pub(super) fn change(lua: &Lua, h: &U, next: &str) -> Result<()> {
    let r = record(lua, h)?;
    let old = {
        let mut d = r.borrow_mut();
        if d.state == next || d.state == "Dead" || d.disabled.contains(next) {
            return Ok(());
        }
        std::mem::replace(&mut d.state, next.into())
    };
    fire(
        lua,
        h,
        "StateChanged",
        (state(lua, &old)?, state(lua, next)?),
    )?;
    for (kind, event) in [
        (
            sentez_types::names::FallingDown,
            sentez_types::names::FallingDown,
        ),
        (sentez_types::names::Ragdoll, sentez_types::names::Ragdoll),
        ("Jumping", "Jumping"),
        ("Freefall", "FreeFalling"),
        ("GettingUp", "GettingUp"),
        ("PlatformStanding", "PlatformStanding"),
    ] {
        if old == kind || next == kind {
            fire(lua, h, event, next == kind)?
        }
    }
    if old == "Seated" || next == "Seated" {
        fire(
            lua,
            h,
            "Seated",
            (next == "Seated", h.get::<Option<U>>("SeatPart")?),
        )?
    }
    if next == "Dead" {
        h.set("Health", 0)?;
        fire(lua, h, "Died", ())?
    }
    Ok(())
}
pub(super) fn flat(v: V) -> V {
    V::new(v.x, 0., v.z)
}
pub(super) fn direction(lua: &Lua, h: &U, v: V) -> Result<()> {
    engine(lua)?.call_function("set", (h, "MoveDirection", LVector3(v)))
}
pub(crate) fn health(lua: &Lua, h: &U) -> Result<()> {
    let r = record(lua, h)?;
    let current = h.get::<f64>("Health")?;
    let hp = if current.is_nan() || r.borrow().state == "Dead" {
        0.
    } else {
        current.clamp(0., h.get::<f64>("MaxHealth")?.max(0.))
    };
    if current != hp {
        h.set("Health", hp)?
    }
    if r.borrow().hp != hp {
        r.borrow_mut().hp = hp;
        fire(lua, h, "HealthChanged", hp)?
    }
    if hp <= 0. {
        change(lua, h, "Dead")?
    }
    Ok(())
}
pub(crate) fn prepare_write(lua: &Lua, h: &U) -> Result<()> {
    record(lua, h).map(|_| ())
}
fn watch(lua: &Lua, (h, c, p): (U, U, U)) -> Result<()> {
    record(lua, &h)?;
    let target = h.clone();
    let model = c.clone();
    let update = lua.create_function(move |lua, ()| {
        if p.get::<Option<U>>("Character")?.as_ref() == Some(&model) {
            health(lua, &target)?
        }
        Ok(())
    })?;
    for key in ["Health", "MaxHealth"] {
        let signal =
            h.call_method::<UserDataRef<signals::LSignal>>("GetPropertyChangedSignal", key)?;
        signals::connect(lua, &signal, update.clone(), false)?;
    }
    engine(lua)?
        .call_function::<()>("set", (&h, "RootPart", c.get::<Option<U>>("PrimaryPart")?))?;
    health(lua, &h)
}
pub(super) fn install(lua: &Lua, native: &Table, e: &Table) -> Result<()> {
    lua.set_app_data(Records::new());
    let api = lua.create_table()?;
    api.set(
        "GetState",
        lua.create_function(|lua, h: U| state(lua, &record(lua, &h)?.borrow().state))?,
    )?;
    api.set(
        "ChangeState",
        lua.create_function(|lua, (h, s): (U, U)| change(lua, &h, &s.get::<String>("Name")?))?,
    )?;
    api.set(
        "GetStateEnabled",
        lua.create_function(|lua, (h, s): (U, U)| {
            Ok(!record(lua, &h)?
                .borrow()
                .disabled
                .contains(&s.get::<String>("Name")?))
        })?,
    )?;
    api.set(
        "SetStateEnabled",
        lua.create_function(|lua, (h, s, on): (U, U, bool)| {
            let r = record(lua, &h)?;
            let name = s.get::<String>("Name")?;
            let changed = if on {
                r.borrow_mut().disabled.remove(&name)
            } else {
                r.borrow_mut().disabled.insert(name)
            };
            if changed {
                fire(lua, &h, "StateEnabledChanged", (s, on))?
            }
            Ok(())
        })?,
    )?;
    api.set(
        "TakeDamage",
        lua.create_function(|lua, (h, n): (U, f64)| {
            if let Some(p) = h.get::<Option<U>>("Parent")? {
                if p.call_method::<Option<U>>("FindFirstChildOfClass", "ForceField")?
                    .is_some()
                {
                    return Ok(());
                }
            }
            record(lua, &h)?;
            h.set("Health", h.get::<f64>("Health")? - n)?;
            health(lua, &h)
        })?,
    )?;
    api.set(
        "Move",
        lua.create_function(
            |lua, (h, v, relative): (U, UserDataRef<LVector3>, Option<bool>)| {
                let mut v = v.0;
                if relative.unwrap_or(false) {
                    if let Some(cam) = lua
                        .globals()
                        .get::<U>("workspace")?
                        .get::<Option<U>>("CurrentCamera")?
                    {
                        // Only the heading: the right vector stays level while the camera pitches.
                        let cf = cam.get::<UserDataRef<LCFrame>>("CFrame")?.0;
                        let right = flat(cf.vector_to_world(V::X_AXIS)).unit();
                        v = right * v.x + right.cross(V::Y_AXIS) * v.z
                    }
                }
                let v = flat(v);
                record(lua, &h)?.borrow_mut().goal = None;
                direction(lua, &h, if v.magnitude() > 1. { v.unit() } else { v })
            },
        )?,
    )?;
    api.set(
        "MoveTo",
        lua.create_function(|lua, (h, v, part): (U, UserDataRef<LVector3>, Option<U>)| {
            let remaining = engine(lua)?.get::<Table>("feel")?.get("move_to_timeout")?;
            record(lua, &h)?.borrow_mut().goal = Some(Goal {
                point: v.0,
                part,
                remaining,
            });
            Ok(())
        })?,
    )?;
    native.set("Humanoid", api)?;
    e.set("watch", lua.create_function(watch)?)?;
    e.set("motion", lua.create_function(super::motion::start)?)
}

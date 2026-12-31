//! `Player`: character loading, removal and respawn.

use super::*;
use crate::datatypes::LCFrame;
use sentez_types::CFrame;

pub(super) fn assign_on_join(lua: &Lua, player: &U) -> Result<()> {
    use crate::instance::{instance_to_lua, InstanceRef};

    if !player.get::<bool>(n::Neutral)? {
        return Ok(());
    }
    let shared = player.borrow::<InstanceRef>()?.shared.clone();
    let team = shared.dm.borrow().team_for_join();
    if let Some(id) = team {
        player.set(n::Team, instance_to_lua(lua, &shared, id)?)?;
    }
    Ok(())
}

pub(super) fn local(lua: &Lua) -> Result<Option<U>> {
    service(lua, "Players")?.get("LocalPlayer")
}

pub(super) fn appearance(lua: &Lua) -> Result<Table> {
    match lua.named_registry_value::<Option<Table>>("appearance")? {
        Some(t) => Ok(t),
        None => {
            let t = lua.create_table()?;
            lua.set_named_registry_value("appearance", &t)?;
            Ok(t)
        }
    }
}

/// Appearance is its own phase: a character exists from assignment, but its appearance only counts as
/// loaded once refill and scripts finished, right before `CharacterAppearanceLoaded`.
pub(super) fn track(lua: &Lua, character: Option<&U>, loaded: bool) -> Result<()> {
    let t = appearance(lua)?;
    t.set("character", character)?;
    t.set("loaded", loaded)
}

pub(super) fn remove(lua: &Lua, p: &U) -> Result<()> {
    if let Some(c) = p.get::<Option<U>>("Character")? {
        let e = engine(lua)?;
        if let Some(stop) = e.get::<Option<Function>>("stopMotion")? {
            e.set("stopMotion", Value::Nil)?;
            stop.call::<()>(())?;
        }
        fire(lua, p, "CharacterRemoving", &c)?;
        p.set("Character", Value::Nil)?;
        c.call_method::<()>("Destroy", ())?
    }
    Ok(())
}

pub(super) fn respawn(lua: &Lua, h: &U, p: U, c: U) -> Result<()> {
    let died = lua.create_function(move |lua, ()| {
        let players = service(lua, "Players")?;
        if players.get::<bool>("CharacterAutoLoads")? {
            let (p, c) = (p.clone(), c.clone());
            let reload = lua.create_function(move |lua, ()| {
                if p.get::<Option<U>>(n::Parent)?.as_ref() == Some(&service(lua, n::Players)?)
                    && local(lua)?.as_ref() == Some(&p)
                    && p.get::<Option<U>>("Character")?.as_ref() == Some(&c)
                    && service(lua, "Players")?.get::<bool>("CharacterAutoLoads")?
                {
                    load(lua, p.clone())?
                }
                Ok(())
            })?;
            lua.globals()
                .get::<Table>("task")?
                .call_function::<()>("delay", (players.get::<f64>("RespawnTime")?, reload))?
        }
        Ok(())
    })?;
    let signal = h.get::<UserDataRef<signals::LSignal>>("Died")?;
    signals::connect(lua, &signal, died, true)?;
    Ok(())
}

pub(super) fn load(lua: &Lua, p: U) -> Result<()> {
    let e = engine(lua)?;
    if !e.get::<bool>("client")? || local(lua)?.as_ref() != Some(&p) {
        return Ok(());
    }
    let ws = lua.globals().get::<U>("workspace")?;
    let s = pad(&ws, &p)?;
    let cfg = config(lua)?.get::<Table>("spawn")?;
    let cf = match &s {
        Some(s) => frame(s)?.mul_cframe(CFrame::from_position(
            V::Y_AXIS * (vec(s, "Size")?.y / 2. + cfg.get::<f32>("lift")?),
        )),
        None => CFrame::from_position(V::Y_AXIS * cfg.get::<f32>("default_height")?),
    };
    let Some((c, h)) = spawn(lua, cf)? else {
        return Ok(());
    };
    copy(lua, "StarterCharacterScripts", &c)?;
    if let (Some(s), Some(root)) = (&s, c.get::<Option<U>>("PrimaryPart")?) {
        let clearance = h.get::<f32>("HipHeight")? + vec(&root, "Size")?.y / 2.;
        let pad = frame(s)?;
        let pos = pad.position + pad.up_vector() * (vec(s, "Size")?.y / 2.) + V::Y_AXIS * clearance;
        let dir = super::super::humanoid::flat(pad.look_vector());
        let at = if dir.magnitude() > cfg.get("forward_epsilon")? {
            CFrame::look_at(pos, pos + dir, V::Y_AXIS)
        } else {
            CFrame::from_position(pos)
        };
        c.call_method::<()>("PivotTo", LCFrame(at))?
    }
    c.set("Name", p.get::<String>("Name")?)?;
    remove(lua, &p)?;
    track(lua, None, false)?;
    c.set("Parent", ws)?;
    track(lua, Some(&c), false)?;
    p.set("Character", &c)?;
    if let Some(s) = s {
        let duration = s.get::<f64>("Duration")?;
        if duration > 0. {
            force_field::protect(lua, &c, duration)?;
        }
    }
    respawn(lua, &h, p.clone(), c.clone())?;
    e.call_function::<()>("watch", (&h, &c, &p))?;
    e.set(
        "stopMotion",
        e.call_function::<Function>("motion", (&h, &c))?,
    )?;
    fire(lua, &p, "CharacterAdded", &c)?;
    refill(lua, &p, "StarterGui", "PlayerGui")?;
    refill(lua, &p, "StarterPack", "Backpack")?;
    scripts(lua, &c)?;
    track(lua, Some(&c), true)?;
    fire(lua, &p, "CharacterAppearanceLoaded", c)
}
pub(super) fn spawn(lua: &Lua, cf: CFrame) -> Result<Option<(U, U)>> {
    let starter = service(lua, "StarterPlayer")?;
    let player = config(lua)?;
    let settings = &*sentez_dom::character::CONFIG;
    let message = player
        .get::<Table>("messages")?
        .get::<String>("invalid_character")?;
    let invalid = || mlua::Error::runtime(message.clone());
    let Some(t) =
        starter.call_method::<Option<U>>("FindFirstChild", settings.starter_character.as_str())?
    else {
        return Ok(None);
    };
    if !t.call_method::<bool>("IsA", "Model")? || !t.get::<bool>("Archivable")? {
        return Err(invalid());
    }
    if find(&t, "Humanoid")?.is_none() {
        return Err(invalid());
    }
    let c = t.call_method::<U>("Clone", ())?;
    let h = find(&c, "Humanoid")?;
    let root = c
        .call_method::<Option<U>>("FindFirstChild", settings.root_name.as_str())?
        .or(c.get::<Option<U>>("PrimaryPart")?);
    if let (Some(h), Some(root)) = (h, root) {
        if root.call_method::<bool>("IsA", "BasePart")?
            && root.call_method::<bool>("IsDescendantOf", &c)?
        {
            if c.get::<Option<U>>("PrimaryPart")?.is_none() {
                c.set("PrimaryPart", root)?;
            }
            c.call_method::<()>("PivotTo", LCFrame(cf))?;
            return Ok(Some((c, h)));
        }
    }
    c.call_method::<()>("Destroy", ())?;
    Err(invalid())
}

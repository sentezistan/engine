//! The single local player exists only after Play has registered server scripts.
use super::{
    avatar::*,
    humanoid::{engine, fire, service},
    motion::{frame, vec},
};
use crate::{datatypes::LCFrame, signals};
use mlua::{AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef, Value};
use sentez_types::{names as n, CFrame, Vector3 as V};
fn local(lua: &Lua) -> Result<Option<U>> {
    service(lua, "Players")?.get("LocalPlayer")
}
fn appearance(lua: &Lua) -> Result<Table> {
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
fn track(lua: &Lua, character: Option<&U>, loaded: bool) -> Result<()> {
    let t = appearance(lua)?;
    t.set("character", character)?;
    t.set("loaded", loaded)
}
fn pad(ws: &U, p: &U) -> Result<Option<U>> {
    let mut first = None;
    let chosen = p.get::<Option<U>>("RespawnLocation")?;
    for s in children(ws, true)? {
        if s.call_method::<bool>("IsA", "SpawnLocation")?
            && s.get::<bool>("Enabled")?
            && (s.get::<bool>("Neutral")?
                || s.get::<Value>("TeamColor")?
                    .equals(&p.get::<Value>("TeamColor")?)?)
        {
            if Some(&s) == chosen.as_ref() {
                return Ok(Some(s));
            }
            first.get_or_insert(s);
        }
    }
    Ok(first)
}
fn remove(lua: &Lua, p: &U) -> Result<()> {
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
fn persistent_gui(item: &U) -> Result<bool> {
    Ok(
        item.call_method::<bool>("IsA", n::LayerCollector)?
            && !item.get::<bool>(n::ResetOnSpawn)?,
    )
}

fn refill(lua: &Lua, p: &U, source: &str, class: &str) -> Result<()> {
    let gui = class == n::PlayerGui;
    let starter = service(lua, source)?;
    let existing = find(p, class)?;
    let first = gui && (existing.is_none() || !appearance(lua)?.get::<bool>(n::PlayerGui)?);
    if gui && !first && !starter.get::<bool>(n::ResetPlayerGuiOnSpawn)? {
        return Ok(());
    }
    let dest = match existing {
        Some(o) => o,
        None => create(lua, class, p)?,
    };
    if !first {
        for item in children(&dest, false)? {
            if !gui || !persistent_gui(&item)? {
                item.call_method::<()>("Destroy", ())?
            }
        }
    }
    let mut added = Vec::new();
    for item in children(&starter, false)? {
        if !item.get::<bool>("Archivable")? || (gui && !first && persistent_gui(&item)?) {
            continue;
        }
        let copy = item.call_method::<U>("Clone", ())?;
        copy.set("Parent", &dest)?;
        added.push(copy.clone());
        added.extend(children(&copy, true)?);
    }
    if gui {
        appearance(lua)?.set(n::PlayerGui, true)?;
    }
    run_scripts(lua, added)
}
fn respawn(lua: &Lua, h: &U, p: U, c: U) -> Result<()> {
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
fn load(lua: &Lua, p: U) -> Result<()> {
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
        let dir = super::humanoid::flat(pad.look_vector());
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
            let shield = create(lua, "ForceField", &c)?;
            service(lua, "Debris")?.call_method::<()>("AddItem", (shield, duration))?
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
fn join(lua: &Lua, (): ()) -> Result<()> {
    if local(lua)?.is_some() {
        return Ok(());
    }
    let e = engine(lua)?;
    let players = service(lua, "Players")?;
    let p = e.call_function::<U>("create", "Player")?;
    p.set(
        "Name",
        config(lua)?
            .get::<Table>("names")?
            .get::<String>("player")?,
    )?;
    p.set("Parent", &players)?;
    e.call_function::<()>("set", (&players, "LocalPlayer", &p))?;
    e.call_function::<()>("inputSetup", &p)?;
    create(lua, n::PlayerGui, &p)?;
    appearance(lua)?.set(n::PlayerGui, false)?;
    fire(lua, &players, "PlayerAdded", &p)?;
    let dest = create(lua, "PlayerScripts", &p)?;
    copy(lua, "StarterPlayerScripts", &dest)?;
    scripts(lua, &dest)?;
    if players.get::<bool>("CharacterAutoLoads")? && p.get::<Option<U>>("Character")?.is_none() {
        load(lua, p)?
    }
    Ok(())
}
fn leave(lua: &Lua, (): ()) -> Result<()> {
    if let Some(p) = local(lua)? {
        let players = service(lua, "Players")?;
        remove(lua, &p)?;
        track(lua, None, false)?;
        fire(lua, &players, "PlayerRemoving", &p)?;
        engine(lua)?.call_function::<()>("set", (players, "LocalPlayer", Value::Nil))?;
        p.call_method::<()>("Destroy", ())?
    }
    Ok(())
}
pub(super) fn install(lua: &Lua, native: &Table, e: &Table) -> Result<()> {
    let players = lua.create_table()?;
    let player = lua.create_table()?;
    players.set(
        "GetPlayers",
        lua.create_function(|lua, ()| lua.create_sequence_from(local(lua)?))?,
    )?;
    players.set(
        "GetPlayerFromCharacter",
        lua.create_function(|lua, (_, c): (U, U)| {
            if let Some(p) = local(lua)? {
                if p.get::<Option<U>>("Character")?.as_ref() == Some(&c) {
                    return Ok(Some(p));
                }
            }
            Ok(None)
        })?,
    )?;
    player.set(
        "HasAppearanceLoaded",
        lua.create_function(|lua, p: U| {
            let t = appearance(lua)?;
            let character = p.get::<Option<U>>("Character")?;
            Ok(character.is_some()
                && t.get::<Option<U>>("character")? == character
                && t.get::<Option<bool>>("loaded")?.unwrap_or_default())
        })?,
    )?;
    let load = lua.create_function(load)?;
    player.set("LoadCharacter", &load)?;
    player.set("LoadCharacterAsync", load)?;
    native.set("Players", players)?;
    native.set("Player", player)?;
    e.set("join", lua.create_function(join)?)?;
    e.set("leave", lua.create_function(leave)?)
}

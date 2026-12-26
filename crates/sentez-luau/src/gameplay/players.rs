//! The single local player exists only after Play has registered server scripts.
use super::{
    base_script::*,
    humanoid::{engine, fire, service},
    instance_calls::*,
    motion::{frame, vec},
    starter_player::*,
};
use crate::signals;
use mlua::{AnyUserData as U, Function, Lua, ObjectLike, Result, Table, UserDataRef, Value};
use sentez_types::{names as n, Vector3 as V};
mod player;
use player::*;
mod spawn_location;
use spawn_location::*;
mod force_field;
mod player_gui;
use player_gui::*;
mod starter_refill;
use starter_refill::*;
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

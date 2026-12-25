//! Private bindings shared only with embedded gameplay modules.
mod avatar;
pub(crate) mod humanoid;
pub(crate) mod input;
mod motion;
mod players;
use crate::{
    convert::lua_to_variant,
    instance::{instance_to_lua, InstanceRef},
    shared::Shared,
    signals,
};
use mlua::{Lua, MultiValue, Table, UserDataRef, Value};
use sentez_dom::starters;
use std::rc::Rc;

pub fn install(lua: &Lua, shared: &Rc<Shared>, prelude: &Table) -> mlua::Result<()> {
    let engine = lua.create_table()?;
    let state = shared.clone();
    engine.set(
        "mannequin",
        lua.create_function(move |lua, cf: UserDataRef<crate::datatypes::LCFrame>| {
            let (model, h) = sentez_dom::character::mannequin(&mut state.dm.borrow_mut(), cf.0)
                .map_err(mlua::Error::external)?;
            Ok((
                instance_to_lua(lua, &state, model)?,
                instance_to_lua(lua, &state, h)?,
            ))
        })?,
    )?;
    let s = shared.clone();
    engine.set(
        "create",
        lua.create_function(move |lua, class: String| {
            let id =
                s.dm.borrow_mut()
                    .create_unchecked(&class)
                    .map_err(mlua::Error::external)?;
            instance_to_lua(lua, &s, id)
        })?,
    )?;
    engine.set(
        "fire",
        lua.create_function(
            |lua, (o, name, args): (UserDataRef<InstanceRef>, String, MultiValue)| {
                signals::fire(lua, &o.shared, o.id, &name, args);
                Ok(())
            },
        )?,
    )?;
    engine.set(
        "set",
        lua.create_function(
            |_, (o, name, val): (UserDataRef<InstanceRef>, String, Value)| {
                let v = lua_to_variant(&val, None)?;
                o.shared
                    .dm
                    .borrow_mut()
                    .set_runtime_property(o.id, &name, v)
                    .map_err(mlua::Error::external)
            },
        )?,
    )?;
    engine.set(
        "run",
        lua.create_function(|lua, (o, source): (UserDataRef<InstanceRef>, String)| {
            let name = o.shared.dm.borrow().full_name(o.id);
            let f = crate::runtime::compile(lua, &o.shared, &source, &name, Some(o.id))?;
            crate::scheduler::resume(lua, &o.shared, lua.create_thread(f)?, ());
            Ok(())
        })?,
    )?;
    engine.set(
        "assigned",
        lua.create_function(|_, (o, key): (UserDataRef<InstanceRef>, String)| {
            Ok(o.shared
                .dm
                .borrow()
                .instance(o.id)
                .is_some_and(|i| i.props.contains_key(&key)))
        })?,
    )?;
    crate::config::install(lua, &engine)?;
    crate::feel::install(lua, &engine)?;
    let native = lua.create_table()?;
    lua.set_named_registry_value("native_services", native.clone())?;
    humanoid::install(lua, &native, &engine)?;
    players::install(lua, &native, &engine)?;
    input::install(lua, &native, &engine)?;
    let methods = prelude.get::<Table>("methods")?;
    if shared.mode.get() != crate::RunMode::Edit {
        let added = starters::ensure(&mut shared.dm.borrow_mut()).map_err(mlua::Error::runtime)?;
        *shared.defaults_added.borrow_mut() = added.into_iter().map(|a| a.name).collect();
    }
    engine.set("client", shared.mode.get() == crate::RunMode::Play)?;
    lua.set_named_registry_value("gameplay", engine.clone())?;
    lua.set_named_registry_value("gameplay_methods", methods.clone())?;
    if shared.mode.get() != crate::RunMode::Edit {
        let run = crate::runtime::compile(
            lua,
            shared,
            starters::BOOTSTRAP_SOURCE,
            &starters::CONFIG.bootstrap,
            None,
        )
        .and_then(|f| f.call::<()>((engine, methods)));
        if let Err(e) = run {
            shared.log(crate::LogKind::Error, e.to_string());
        }
    }
    Ok(())
}

/// Engine bridge handed to the chunk of default player-script modules so they can install themselves.
pub(crate) fn engine_arguments(
    lua: &Lua,
    shared: &Shared,
    module: sentez_types::InstanceId,
) -> Option<(Table, Table)> {
    if !starters::is_player_script(&shared.dm.borrow(), module) {
        return None;
    }
    Some((
        lua.named_registry_value("gameplay").ok()?,
        lua.named_registry_value("gameplay_methods").ok()?,
    ))
}
pub fn invoke(lua: &Lua, shared: &Shared, name: &str) {
    let result = lua
        .named_registry_value::<Table>("gameplay")
        .and_then(|t| t.get::<Value>(name))
        .and_then(|v| match v {
            Value::Function(f) => f.call::<()>(()),
            _ => Ok(()),
        });
    if let Err(e) = result {
        shared.log_error(&e);
    }
}

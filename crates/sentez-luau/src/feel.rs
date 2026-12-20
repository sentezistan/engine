//! Character feel presets from `data/characters/default/movement.toml`, exposed to the embedded
//! movement module as `engine.feel` and switchable with `engine.applyFeel(name)`.
use mlua::{Lua, Table};

const SOURCE: &str = include_str!("../../../data/characters/default/movement.toml");

pub(crate) fn to_lua(lua: &Lua, v: &toml::Value) -> mlua::Result<mlua::Value> {
    use mlua::{IntoLua, Value};
    Ok(match v {
        toml::Value::Float(f) => Value::Number(*f),
        toml::Value::Integer(i) => Value::Number(*i as f64),
        toml::Value::Boolean(b) => Value::Boolean(*b),
        toml::Value::String(s) => s.as_str().into_lua(lua)?,
        toml::Value::Array(a) => {
            let t = lua.create_table()?;
            for item in a {
                t.push(to_lua(lua, item)?)?;
            }
            Value::Table(t)
        }
        toml::Value::Table(m) => {
            let t = lua.create_table()?;
            for (k, item) in m {
                t.set(k.as_str(), to_lua(lua, item)?)?;
            }
            Value::Table(t)
        }
        toml::Value::Datetime(d) => d.to_string().into_lua(lua)?,
    })
}

fn parse() -> toml::Table {
    SOURCE.parse().expect("movement.toml is valid")
}

fn apply_preset(lua: &Lua, feel: &Table, name: &str) -> mlua::Result<bool> {
    let doc = parse();
    let name = doc["aliases"]
        .get(name)
        .and_then(toml::Value::as_str)
        .unwrap_or(name);
    let Some(preset) = doc["presets"].get(name).and_then(toml::Value::as_table) else {
        return Ok(false);
    };
    let mut merged = doc["base"].as_table().cloned().unwrap_or_default();
    merged.extend(preset.clone());
    for (k, v) in &merged {
        feel.set(k.as_str(), to_lua(lua, v)?)?;
    }
    feel.set("preset", name)?;
    Ok(true)
}

pub fn install(lua: &Lua, engine: &Table) -> mlua::Result<()> {
    let doc = parse();
    let feel = lua.create_table()?;
    for (k, v) in &doc {
        if k != "base" && k != "presets" {
            feel.set(k.as_str(), to_lua(lua, v)?)?;
        }
    }
    let target = feel.clone();
    engine.set(
        "applyFeel",
        lua.create_function(move |lua, name: String| apply_preset(lua, &target, &name))?,
    )?;
    let default = doc["default_preset"].as_str().unwrap_or_default();
    if !apply_preset(lua, &feel, default)? {
        return Err(mlua::Error::runtime(format!(
            "unknown default feel preset {default}"
        )));
    }
    engine.set("feel", feel)
}

//! Gameplay configuration tables from `data/`, exposed to the embedded gameplay modules as `engine.config.<file stem>`.
use crate::feel::to_lua;
use mlua::{Lua, Table};

macro_rules! data_file {
    ($stem:literal, $path:literal) => {
        ($stem, include_str!($path))
    };
}

const FILES: &[(&str, &str)] = &[
    data_file!("camera", "../../../data/config/camera.toml"),
    data_file!("animate", "../../../data/config/animate.toml"),
    data_file!("animation", "../../../data/config/animation.toml"),
    data_file!("default_rig", "../../../data/characters/default/rig.toml"),
    data_file!("player", "../../../data/config/player.toml"),
    data_file!(
        "primitive_rig",
        "../../../data/characters/primitive/rig.toml"
    ),
];

pub fn install(lua: &Lua, engine: &Table) -> mlua::Result<()> {
    let config = lua.create_table()?;
    for &(stem, source) in FILES {
        let doc: toml::Table = source
            .parse()
            .map_err(|e| mlua::Error::runtime(format!("{stem}: {e}")))?;
        config.set(stem, to_lua(lua, &toml::Value::Table(doc))?)?;
    }
    engine.set("config", config)
}

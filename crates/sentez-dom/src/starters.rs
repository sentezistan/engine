//! Starter instance definitions shared by templates, editor and runtime.
use crate::DataModel;
use sentez_types::{names, InstanceId, Variant};
use std::sync::LazyLock;
#[derive(serde::Deserialize)]
pub struct Defaults {
    service: String,
    container: String,
    character: String,
    module: String,
    client: String,
    player_module: String,
    animate: String,
    pub insert: String,
    pub restore: String,
    bootstrap: [String; 6],
}
pub static CONFIG: LazyLock<Defaults> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/gameplay/defaults.toml")).expect("starter schema")
});
macro_rules! source {
    ($file:literal) => {
        include_str!(concat!("../../../data/gameplay/", $file, ".luau"))
    };
}
pub fn bootstrap() -> impl Iterator<Item = (&'static str, &'static str)> {
    CONFIG.bootstrap.iter().map(String::as_str).zip([
        source!("players"),
        source!("avatar"),
        source!("humanoid"),
        source!("movement"),
        source!("camera"),
        source!("input"),
    ])
}
pub fn container(dm: &DataModel, character: bool) -> Option<InstanceId> {
    dm.find_first_child_of_class(
        dm.find_service(&CONFIG.service)?,
        if character {
            &CONFIG.character
        } else {
            &CONFIG.container
        },
    )
}
pub fn existing(dm: &DataModel, parent: InstanceId, name: &str) -> Option<InstanceId> {
    dm.children(parent)
        .iter()
        .rev()
        .copied()
        .find(|&id| dm.name(id) == name)
}
/// Class, name and original source of every default script a container should hold.
pub fn entries(character: bool) -> Vec<(&'static str, &'static str, &'static str)> {
    let cfg = &*CONFIG;
    if character {
        return vec![(&cfg.client, &cfg.animate, source!("animate"))];
    }
    bootstrap()
        .chain([(cfg.player_module.as_str(), source!("controls"))])
        .map(|(name, src)| (cfg.module.as_str(), name, src))
        .collect()
}
/// Names of default scripts the container lacks.
pub fn missing(dm: &DataModel, parent: InstanceId) -> Vec<&'static str> {
    let character = container(dm, true) == Some(parent);
    entries(character)
        .into_iter()
        .filter(|(_, name, _)| existing(dm, parent, name).is_none())
        .map(|(_, name, _)| name)
        .collect()
}
fn write(dm: &mut DataModel, parent: InstanceId, overwrite: bool) -> Result<(), String> {
    let character = container(dm, true) == Some(parent);
    for (class, name, src) in entries(character) {
        let found = existing(dm, parent, name);
        let result = match found {
            Some(id) if overwrite => {
                dm.set_property(id, names::Source, Variant::String(src.into()))
            }
            Some(_) => continue,
            None => dm.create(class).and_then(|id| {
                dm.set_property(id, names::Name, Variant::String(name.into()))?;
                dm.set_property(id, names::Source, Variant::String(src.into()))?;
                dm.set_parent(id, Some(parent))
            }),
        };
        result.map_err(|e| e.to_string())?;
    }
    Ok(())
}
/// Adds default scripts that are missing and leaves existing (possibly edited) ones alone.
pub fn insert(dm: &mut DataModel, parent: InstanceId) -> Result<(), String> {
    write(dm, parent, false)
}
/// Adds missing default scripts and resets the source of existing ones to the original.
pub fn restore(dm: &mut DataModel, parent: InstanceId) -> Result<(), String> {
    write(dm, parent, true)
}
pub fn populate(dm: &mut DataModel) -> Result<(), String> {
    let service = dm.get_service(&CONFIG.service).map_err(|e| e.to_string())?;
    for character in [false, true] {
        if container(dm, character).is_none() {
            let class = if character {
                &CONFIG.character
            } else {
                &CONFIG.container
            };
            let id = dm.create_unchecked(class).map_err(|e| e.to_string())?;
            dm.set_parent(id, Some(service))
                .map_err(|e| e.to_string())?;
        }
        if let Some(parent) = container(dm, character) {
            insert(dm, parent)?;
        }
    }
    Ok(())
}

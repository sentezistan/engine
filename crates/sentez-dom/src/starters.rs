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
    animate: String,
    pub insert: String,
    pub restore: String,
    pub bootstrap: String,
    modules: Vec<ModuleDef>,
}
#[derive(serde::Deserialize)]
struct ModuleDef {
    name: String,
    file: String,
}
pub static CONFIG: LazyLock<Defaults> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/gameplay/defaults.toml")).expect("starter schema")
});
macro_rules! source {
    ($file:literal) => {
        include_str!(concat!("../../../data/gameplay/", $file, ".luau"))
    };
}
/// Source of the small client bootstrap that requires the PlayerModule found in the tree.
pub const BOOTSTRAP_SOURCE: &str = source!("bootstrap");
const SOURCES: &[(&str, &str)] = &[
    ("player_module", source!("player_module")),
    ("control_module", source!("control_module")),
    ("camera_module", source!("camera_module")),
    ("camera_projection", source!("camera_projection")),
    ("config", source!("config")),
];
fn module_source(file: &str) -> &'static str {
    SOURCES
        .iter()
        .find(|(stem, _)| *stem == file)
        .map_or("", |(_, src)| src)
}
/// True for ModuleScripts that live under the player-scripts containers and may receive the engine bridge.
pub fn is_player_script(dm: &DataModel, id: InstanceId) -> bool {
    let mut at = dm.parent(id);
    while let Some(p) = at {
        if matches!(dm.class(p), Some(c) if c == CONFIG.container || c == names::PlayerScripts) {
            return true;
        }
        at = dm.parent(p);
    }
    false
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
    cfg.modules
        .iter()
        .map(|m| (cfg.module.as_str(), m.name.as_str(), module_source(&m.file)))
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
    write(dm, parent, true)?;
    // Restoring the player package also restores the per-spawn script.
    if container(dm, false) == Some(parent) {
        if let Some(character) = container(dm, true) {
            write(dm, character, true)?;
        } else {
            populate(dm)?;
        }
    }
    Ok(())
}
/// Fills the starter containers of a place that has no player scripts at all (legacy or empty places).
/// A container that still holds anything is left alone, so a module the user deleted stays deleted.
pub fn ensure(dm: &mut DataModel) -> Result<(), String> {
    if let Some(player_scripts) = container(dm, false) {
        if !dm.children(player_scripts).is_empty() {
            return Ok(());
        }
    }
    populate(dm)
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

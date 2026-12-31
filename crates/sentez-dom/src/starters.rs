//! Starter instance definitions shared by templates, editor and runtime.
use crate::DataModel;
use sentez_types::{names, InstanceId, Variant};
use std::sync::LazyLock;
#[derive(Debug, serde::Deserialize)]
pub struct Defaults {
    pub service: String,
    container: String,
    character: String,
    module: String,
    client: String,
    animate: String,
    loader: String,
    pub insert: String,
    pub restore: String,
    modules: Vec<ModuleDef>,
}
#[derive(Debug, serde::Deserialize)]
struct ModuleDef {
    name: String,
    file: String,
    legacy: Option<(usize, u32)>,
    #[serde(skip)]
    source: &'static str,
}
impl Defaults {
    /// Parses the module table and binds every entry to its embedded source. A name or file listed twice,
    /// an entry without a source, a source no entry uses, or an empty source is rejected.
    pub fn load(toml_text: &str, sources: &[(&'static str, &'static str)]) -> Result<Self, String> {
        let mut defaults: Self =
            toml::from_str(toml_text).map_err(|e| format!("defaults.toml: {e}"))?;
        let mut names = std::collections::HashSet::new();
        let mut files = std::collections::HashSet::new();
        for module in &mut defaults.modules {
            if module.name.is_empty() || !names.insert(module.name.clone()) {
                return Err(format!(
                    "defaults.toml: module name {:?} is empty or listed twice",
                    module.name
                ));
            }
            if !files.insert(module.file.clone()) {
                return Err(format!(
                    "defaults.toml: file {:?} is listed twice",
                    module.file
                ));
            }
            let (_, source) = sources
                .iter()
                .find(|(stem, _)| *stem == module.file)
                .ok_or_else(|| {
                    format!(
                        "defaults.toml: module {} has no source {:?}",
                        module.name, module.file
                    )
                })?;
            if source.trim().is_empty() {
                return Err(format!("defaults.toml: source {:?} is empty", module.file));
            }
            module.source = source;
        }
        if let Some((stem, _)) = sources.iter().find(|(stem, _)| !files.contains(*stem)) {
            return Err(format!(
                "defaults.toml: source {stem:?} is not used by any module"
            ));
        }
        Ok(defaults)
    }
}
pub static CONFIG: LazyLock<Defaults> = LazyLock::new(|| {
    Defaults::load(
        include_str!("../../../data/gameplay/defaults.toml"),
        &SOURCES,
    )
    .expect("starter schema")
});
macro_rules! source {
    ($file:literal) => {
        include_str!(concat!("../../../data/gameplay/", $file, ".luau"))
    };
}
pub const MOVEMENT_RULES: &str = source!("movement_rules");
pub const LIFE_RULES: &str = source!("life_rules");

static SOURCES: LazyLock<Vec<(&str, &str)>> = LazyLock::new(|| {
    vec![
        ("player_module", source!("player_module")),
        ("control_module", source!("control_module")),
        ("camera_module", source!("camera_module")),
        ("config", SETTINGS.as_str()),
    ]
});
static SETTINGS: LazyLock<String> = LazyLock::new(|| {
    fn literal(value: &toml::Value) -> String {
        match value {
            toml::Value::Table(items) => {
                let fields: Vec<_> = items
                    .iter()
                    .map(|(key, item)| format!("[{key:?}] = {}", literal(item)))
                    .collect();
                format!("{{\n{}\n}}", fields.join(",\n"))
            }
            toml::Value::Array(items) => format!(
                "{{{}}}",
                items.iter().map(literal).collect::<Vec<_>>().join(", ")
            ),
            toml::Value::String(s) => format!("{s:?}"),
            _ => value.to_string(),
        }
    }
    let mut source = source!("config").to_owned();
    for (key, text) in [
        (
            "$PLAYER",
            include_str!("../../../data/config/player/player.toml"),
        ),
        (
            "$CAMERA",
            include_str!("../../../data/config/engine/camera.toml"),
        ),
        (
            "$ANIMATE",
            include_str!("../../../data/config/player/animate.toml"),
        ),
        (
            "$ANIMATION",
            include_str!("../../../data/config/engine/animation.toml"),
        ),
        (
            "$MOVEMENT",
            include_str!("../../../data/characters/default/movement.toml"),
        ),
    ] {
        let doc = toml::from_str(text).expect("valid starter settings");
        source = source.replace(key, &literal(&doc));
    }
    source
});
/// Whether a saved module is an untouched default from before the private engine table was removed.
pub fn outdated_default(dm: &DataModel, id: InstanceId, source: &str) -> bool {
    let Some(parent) = dm.parent(id) else {
        return false;
    };
    if !matches!(dm.class(parent), Some(c) if c == CONFIG.container || c == names::PlayerScripts) {
        return false;
    }
    let legacy = CONFIG
        .modules
        .iter()
        .find(|m| m.name == dm.name(id))
        .and_then(|m| m.legacy);
    let normalized = source.replace("\r\n", "\n");
    legacy.is_some_and(|(len, checksum)| {
        normalized.len() == len && crc32fast::hash(normalized.as_bytes()) == checksum
    })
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
        .map(|m| (cfg.module.as_str(), m.name.as_str(), m.source))
        .chain(std::iter::once((
            cfg.client.as_str(),
            cfg.loader.as_str(),
            source!("player_scripts_loader"),
        )))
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
/// A default script that was actually created.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    pub id: InstanceId,
    pub name: &'static str,
}
fn write(dm: &mut DataModel, parent: InstanceId, overwrite: bool) -> Result<Vec<Added>, String> {
    let character = container(dm, true) == Some(parent);
    let mut added = Vec::new();
    for (class, name, src) in entries(character) {
        match existing(dm, parent, name) {
            Some(id) if overwrite => dm
                .set_property(id, names::Source, Variant::String(src.into()))
                .map_err(|e| e.to_string())?,
            Some(_) => {}
            None => {
                let id = dm
                    .create(class)
                    .and_then(|id| {
                        dm.set_property(id, names::Name, Variant::String(name.into()))?;
                        dm.set_property(id, names::Source, Variant::String(src.into()))?;
                        dm.set_parent(id, Some(parent))?;
                        Ok(id)
                    })
                    .map_err(|e| e.to_string())?;
                added.push(Added { id, name });
            }
        }
    }
    Ok(added)
}
/// Adds default scripts that are missing and leaves existing (possibly edited) ones alone.
pub fn insert(dm: &mut DataModel, parent: InstanceId) -> Result<Vec<Added>, String> {
    write(dm, parent, false)
}
/// Adds missing default scripts and resets the source of existing ones to the original.
pub fn restore(dm: &mut DataModel, parent: InstanceId) -> Result<(), String> {
    write(dm, parent, true).map(drop)
}
fn ensure_character(dm: &mut DataModel, service: InstanceId) -> Result<(), crate::DomError> {
    let name = &crate::character::CONFIG.starter_character;
    if dm.find_first_child(service, name, false).is_none() {
        let (model, _) = crate::character::mannequin(dm, sentez_types::CFrame::IDENTITY)?;
        dm.set_property(model, names::Name, Variant::String(name.clone()))?;
        dm.set_parent(model, Some(service))?;
    }
    Ok(())
}

/// Records that the starter content now belongs to the place, so deletions stick.
pub fn mark(dm: &mut DataModel) {
    dm.set_metadata(
        &crate::character::CONFIG.starter_metadata,
        Some(CONFIG.service.clone()),
    );
}

/// Only pre-template places need a compatibility pass. Empty folders can be intentional.
pub fn ensure(dm: &mut DataModel) -> Result<Vec<Added>, String> {
    if dm
        .metadata(&crate::character::CONFIG.starter_metadata)
        .is_some()
    {
        return Ok(Vec::new());
    }
    if let Some(player_scripts) = container(dm, false) {
        if !dm.children(player_scripts).is_empty() {
            let service = dm.get_service(&CONFIG.service).map_err(|e| e.to_string())?;
            ensure_character(dm, service).map_err(|e| e.to_string())?;
            mark(dm);
            return Ok(Vec::new());
        }
    }
    populate(dm)
}
/// Install editable gameplay rules only when creating a new character package.
pub fn install_package(dm: &mut DataModel) -> Result<(), crate::DomError> {
    let cfg = &*crate::character::CONFIG;
    let service = dm.get_service(&CONFIG.service)?;
    if dm
        .find_first_child(service, &cfg.package_folder, false)
        .is_some()
    {
        return Ok(());
    }
    let folder = dm.create(names::Folder)?;
    let name = Variant::String(cfg.package_folder.clone());
    dm.set_property(folder, names::Name, name)?;
    for (name, source) in [
        (&cfg.movement_rules, MOVEMENT_RULES),
        (&cfg.life_rules, LIFE_RULES),
    ] {
        let module = dm.create(names::ModuleScript)?;
        dm.set_property(module, names::Name, Variant::String(name.clone()))?;
        dm.set_property(module, names::Source, Variant::String(source.into()))?;
        dm.set_parent(module, Some(folder))?;
    }
    dm.set_parent(folder, Some(service))?;
    dm.set_metadata(&cfg.package_metadata, Some(cfg.package_folder.clone()));
    Ok(())
}

pub fn populate(dm: &mut DataModel) -> Result<Vec<Added>, String> {
    let mut added = Vec::new();
    let service = dm.get_service(&CONFIG.service).map_err(|e| e.to_string())?;
    ensure_character(dm, service).map_err(|e| e.to_string())?;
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
            added.extend(insert(dm, parent)?);
        }
    }
    mark(dm);
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCES: &[(&str, &str)] = &[("a", "return 1"), ("b", "return 2")];
    fn text(modules: &str) -> String {
        format!(
            "service='S'\ncontainer='C'\ncharacter='H'\nmodule='M'\nclient='L'\nanimate='A'\nloader='L'\ninsert='i'\nrestore='r'\nmodules=[{modules}]"
        )
    }
    fn load(modules: &str, sources: &[(&'static str, &'static str)]) -> Result<Defaults, String> {
        Defaults::load(&text(modules), sources)
    }

    #[test]
    fn the_shipped_inventory_matches_its_sources() {
        assert_eq!(entries(false).len(), CONFIG.modules.len() + 1);
        assert!(entries(false).iter().all(|e| !e.2.trim().is_empty()));
    }

    #[test]
    fn a_matching_inventory_binds_each_name_to_its_source() {
        let d = load("{name='X',file='a'},{name='Y',file='b'}", SOURCES).unwrap();
        assert_eq!(d.modules[1].source, "return 2");
    }

    #[test]
    fn extra_missing_duplicate_and_empty_entries_are_rejected() {
        let two = "{name='X',file='a'},{name='Y',file='b'}";
        assert!(load("{name='X',file='a'}", SOURCES)
            .unwrap_err()
            .contains("not used"));
        assert!(load(&format!("{two},{{name='Z',file='c'}}"), SOURCES)
            .unwrap_err()
            .contains("no source"));
        assert!(load("{name='X',file='a'},{name='X',file='b'}", SOURCES)
            .unwrap_err()
            .contains("twice"));
        assert!(load("{name='X',file='a'},{name='Y',file='a'}", SOURCES)
            .unwrap_err()
            .contains("twice"));
        assert!(load("{name='',file='a'},{name='Y',file='b'}", SOURCES).is_err());
        assert!(load(two, &[("a", "return 1"), ("b", "  \n")])
            .unwrap_err()
            .contains("empty"));
    }
}

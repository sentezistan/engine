//! "New place" templates. Add one by dropping a `.toml` in `data/templates/` and listing it
//! in `BUILTIN` below.

use crate::textprops;
use sentez_dom::DataModel;
use sentez_reflection::ClassDb;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::sync::Arc;

const BUILTIN: &[(&str, &[u8])] = &[
    (
        include_str!("../../../data/templates/baseplate.toml"),
        include_bytes!("../../../data/templates/baseplate.png"),
    ),
    (
        include_str!("../../../data/templates/classic_baseplate.toml"),
        include_bytes!("../../../data/templates/classic_baseplate.png"),
    ),
    (
        include_str!("../../../data/templates/flat_terrain.toml"),
        include_bytes!("../../../data/templates/flat_terrain.png"),
    ),
    (
        include_str!("../../../data/templates/empty.toml"),
        include_bytes!("../../../data/templates/empty.png"),
    ),
];

#[derive(Deserialize, Clone)]
pub struct Template {
    #[serde(skip)]
    pub thumbnail: &'static [u8],
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    default_project: bool,
    #[serde(default)]
    pub starter_content: bool,
    pub name: String,
    pub description: String,
    /// Property overrides on instances a new place already has (Camera, Terrain, services).
    #[serde(default)]
    pub set: Vec<TemplateSet>,
    #[serde(default)]
    pub instance: Vec<TemplateInstance>,
}

#[derive(Deserialize, Clone)]
pub struct TemplateSet {
    /// Dotted path from `game`, e.g. `Workspace.Camera`.
    pub path: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

#[derive(Deserialize, Clone)]
pub struct TemplateInstance {
    #[serde(default)]
    requires_character: bool,
    /// Dotted path from `game`, e.g. `Workspace` or `Workspace.Map`.
    pub parent: String,
    pub class: String,
    #[serde(default)]
    pub props: BTreeMap<String, toml::Value>,
}

pub fn builtin() -> Vec<Template> {
    BUILTIN
        .iter()
        .map(|&(source, thumbnail)| {
            let mut template: Template =
                toml::from_str(source).expect("built-in template is valid");
            template.thumbnail = thumbnail;
            template
        })
        .collect()
}

/// Visible projects in picker order, with the default selection first.
pub fn visible() -> Vec<Template> {
    let mut templates = builtin();
    templates.retain(|t| !t.hidden);
    templates.sort_by_key(|t| !t.default_project);
    templates
}

fn resolve(dm: &DataModel, path: &str) -> Option<sentez_types::InstanceId> {
    path.split('.')
        .try_fold(dm.root(), |at, part| dm.find_first_child(at, part, false))
}

pub fn instantiate(db: Arc<ClassDb>, t: &Template) -> Result<DataModel, String> {
    instantiate_with_character(db, t, t.starter_content)
}

/// Select the character package independently of the scene template.
pub fn instantiate_with_character(
    db: Arc<ClassDb>,
    t: &Template,
    enabled: bool,
) -> Result<DataModel, String> {
    use sentez_types::{names, Variant};

    let mut dm = DataModel::new(db.clone());
    for set in &t.set {
        let id = resolve(&dm, &set.path)
            .ok_or_else(|| format!("template path {} not found", set.path))?;
        let class = dm.class(id).unwrap_or_default().to_owned();
        for (k, raw) in &set.props {
            let v = textprops::parse(&db, &class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
    }
    for inst in &t.instance {
        if inst.requires_character && !enabled {
            continue;
        }
        let mut parent = dm.root();
        for part in inst.parent.split('.') {
            parent = dm
                .find_first_child(parent, part, false)
                .ok_or_else(|| format!("template parent {} not found", inst.parent))?;
        }
        let id = dm
            .create_unchecked(&inst.class)
            .map_err(|e| e.to_string())?;
        for (k, raw) in &inst.props {
            let v = textprops::parse(&db, &inst.class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
        dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    }
    let players = dm.get_service(names::Players).map_err(|e| e.to_string())?;
    dm.set_property(players, names::CharacterAutoLoads, Variant::Bool(enabled))
        .map_err(|e| e.to_string())?;
    if enabled {
        sentez_dom::starters::populate(&mut dm)?;
        sentez_dom::starters::install_package(&mut dm).map_err(|e| e.to_string())?;
    } else {
        sentez_dom::starters::mark(&mut dm);
    }
    dm.drain_events();
    Ok(dm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picker_defaults_to_one_empty_project() {
        let list = visible();
        assert_eq!(list.iter().filter(|t| t.default_project).count(), 1);
        assert_eq!(list[0].name, "Empty");
        assert!(list[0].instance.is_empty());
        assert!(!list[0].starter_content);
    }

    #[test]
    fn every_builtin_template_instantiates() {
        let db = sentez_reflection::embedded();
        for t in builtin() {
            instantiate(db.clone(), &t).unwrap_or_else(|e| panic!("{}: {e}", t.name));
        }
    }

    fn place(name: &str) -> DataModel {
        let t = builtin().into_iter().find(|t| t.name == name).unwrap();
        instantiate(sentez_reflection::embedded(), &t).unwrap()
    }

    #[test]
    fn every_template_has_camera_terrain_and_current_camera() {
        for t in builtin() {
            let dm = place(&t.name);
            let ws = dm.find_service("Workspace").unwrap();
            let cam = dm.find_first_child_of_class(ws, "Camera");
            assert!(cam.is_some(), "{}: Camera", t.name);
            assert!(
                dm.find_first_child_of_class(ws, "Terrain").is_some(),
                "{}: Terrain",
                t.name
            );
            assert_eq!(
                dm.property(ws, "CurrentCamera"),
                Some(sentez_types::Variant::Ref(cam)),
                "{}",
                t.name
            );
        }
    }

    #[test]
    fn baseplate_matches_studio_defaults() {
        let dm = place("Baseplate");
        let ws = dm.find_service("Workspace").unwrap();
        let bp = dm.find_first_child(ws, "Baseplate", false).unwrap();
        assert_eq!(
            dm.property(bp, "Size").unwrap().as_vector3().unwrap(),
            sentez_types::Vector3::new(2048.0, 16.0, 2048.0)
        );
        let lighting = dm.find_service("Lighting").unwrap();
        for child in ["Sky", "Atmosphere", "SunRays", "Bloom", "DepthOfField"] {
            assert!(
                dm.find_first_child(lighting, child, false).is_some(),
                "{child}"
            );
        }
        let spawn = dm.find_first_child(ws, "SpawnLocation", false).unwrap();
        let texture = dm.find_first_child_of_class(bp, "Texture").unwrap();
        let decal = dm.find_first_child_of_class(spawn, "Decal").unwrap();
        let top = dm
            .db()
            .enum_info("NormalId")
            .unwrap()
            .by_name("Top")
            .unwrap()
            .value;
        for (surface, image) in [(texture, "baseplate.png"), (decal, "spawn.png")] {
            let id = match dm.property(surface, "Texture") {
                Some(sentez_types::Variant::Content(v) | sentez_types::Variant::String(v)) => v,
                other => panic!("{image}: {other:?}"),
            };
            assert_eq!(id, format!("builtin://surfaces/{image}"));
            assert_eq!(
                dm.property(surface, "Face").unwrap().as_enum_value(),
                Some(top)
            );
        }
    }

    #[test]
    fn classic_baseplate_has_no_spawn_and_no_lighting_children() {
        let dm = place("Classic Baseplate");
        let ws = dm.find_service("Workspace").unwrap();
        assert!(dm.find_first_child(ws, "SpawnLocation", false).is_none());
        let lighting = dm.find_service("Lighting").unwrap();
        assert!(dm.children(lighting).is_empty());
    }

    #[test]
    fn flat_terrain_has_no_baseplate() {
        let dm = place("Flat Terrain");
        let ws = dm.find_service("Workspace").unwrap();
        assert!(dm.find_first_child(ws, "Baseplate", false).is_none());
    }
}

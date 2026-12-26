//! Shared default character contract for Play and scene extraction.
use crate::{DataModel, DomError};
use sentez_types::{names as n, CFrame, Color3, InstanceId, Variant, Vector3};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
pub struct Character {
    pub starter_metadata: String,
    pub starter_character: String,
    pub rig_attribute: String,
    pub default_rig: String,
    pub primitive_rig: String,
    pub role_attribute: String,
    pub collider_role: String,
    pub visual_role: String,
    pub visual_name: String,
    pub visual_color: (f32, f32, f32),
    pub visual_size: (f32, f32, f32),
    pub tint_cache: usize,
    pub ignored_properties: Vec<String>,
    pub ignored_notice: String,
    pub part_attribute: String,
    pub root_name: String,
    pub root_size: (f32, f32, f32),
    pub height: f32,
    pub facing_degrees: f32,
}
#[derive(Debug, Deserialize)]
pub struct Rig {
    pub source: String,
    pub skin: String,
    pub mesh: String,
    #[serde(default)]
    pub bone: Vec<Bone>,
}
impl Rig {
    pub fn parse(text: &str) -> Result<Self, String> {
        let rig: Self = toml::from_str(text).map_err(|e| format!("rig.toml: {e}"))?;
        rig.validate()?;
        Ok(rig)
    }

    /// Bone names must be unique and non-empty, and every parent must be a bone listed before it
    /// (or the empty name for the mesh object), which also excludes cycles.
    pub fn validate(&self) -> Result<(), String> {
        let mut seen = std::collections::HashSet::new();
        for (row, bone) in self.bone.iter().enumerate() {
            if bone.name.is_empty() {
                return Err(format!("bone {row} has no name"));
            }
            if !bone.parent.is_empty() && !seen.contains(bone.parent.as_str()) {
                return Err(format!(
                    "bone {} has parent {:?} which is not listed before it",
                    bone.name, bone.parent
                ));
            }
            if !seen.insert(bone.name.as_str()) {
                return Err(format!("bone {} is listed twice", bone.name));
            }
        }
        if self.bone.is_empty() {
            return Err("rig lists no bones".to_owned());
        }
        Ok(())
    }
}
#[derive(Debug, Deserialize)]
pub struct Bone {
    pub name: String,
    pub parent: String,
    pub part: String,
}
pub static CONFIG: LazyLock<Character> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Player {
        character: Character,
    }
    toml::from_str::<Player>(include_str!("../../../data/config/player.toml"))
        .expect("character configuration")
        .character
});
/// Key names bound to the default movement controls.
pub static MOVEMENT_KEYS: LazyLock<Vec<String>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct Player {
        input: Input,
    }
    #[derive(Deserialize)]
    struct Input {
        keys: std::collections::BTreeMap<String, String>,
    }
    toml::from_str::<Player>(include_str!("../../../data/config/player.toml"))
        .expect("player input keys")
        .input
        .keys
        .into_values()
        .collect()
});
pub static RIG: LazyLock<Rig> = LazyLock::new(|| {
    Rig::parse(include_str!("../../../data/characters/default/rig.toml")).expect("default rig")
});

/// The skinned mesh object the renderer draws for this instance, if it is one.
pub fn skinned_mesh(dm: &DataModel, id: InstanceId) -> bool {
    dm.is_a(id, n::MeshPart)
        && dm
            .property(id, n::MeshId)
            .is_some_and(|v| v.as_str() == Some(RIG.source.as_str()))
        && dm
            .property(id, n::HasSkinnedMesh)
            .and_then(|v| v.as_bool())
            .unwrap_or_default()
}

/// Build off-world so CharacterAdded observers always see the complete skeleton.
///
/// The collider (`HumanoidRootPart`) and the visual (`MeshPart` carrying the bones) are separate
/// objects; their sizes are independent and each is tagged with a role attribute.
pub fn mannequin(dm: &mut DataModel, cf: CFrame) -> Result<(InstanceId, InstanceId), DomError> {
    mannequin_with(dm, cf, &RIG)
}

/// [`mannequin`] for an explicit rig table; a malformed table is an error and nothing is created.
pub fn mannequin_with(
    dm: &mut DataModel,
    cf: CFrame,
    rig: &Rig,
) -> Result<(InstanceId, InstanceId), DomError> {
    rig.validate().map_err(DomError::Rig)?;
    let model = dm.create(n::Model)?;
    let root = dm.create(n::Part)?;
    let (x, y, z) = CONFIG.root_size;
    dm.set_property(root, n::Name, Variant::String(CONFIG.root_name.clone()))?;
    dm.set_property(root, n::Size, Variant::Vector3(Vector3::new(x, y, z)))?;
    dm.set_property(root, n::Transparency, Variant::Float(1.0))?;
    dm.set_property(root, n::CFrame, Variant::CFrame(cf))?;
    dm.set_attribute(
        root,
        &CONFIG.role_attribute,
        Some(Variant::String(CONFIG.collider_role.clone())),
    );
    dm.set_parent(root, Some(model))?;
    dm.set_property(model, n::PrimaryPart, Variant::Ref(Some(root)))?;
    let humanoid = dm.create(n::Humanoid)?;
    dm.set_parent(humanoid, Some(model))?;
    let animator = dm.create(n::Animator)?;
    dm.set_parent(animator, Some(humanoid))?;
    dm.set_attribute(
        humanoid,
        &CONFIG.rig_attribute,
        Some(Variant::String(CONFIG.default_rig.clone())),
    );
    let mesh = dm.create(n::MeshPart)?;
    let (vx, vy, vz) = CONFIG.visual_size;
    let (r, g, b) = CONFIG.visual_color;
    dm.set_property(mesh, n::Name, Variant::String(CONFIG.visual_name.clone()))?;
    dm.set_property(mesh, n::MeshId, Variant::Content(rig.source.clone()))?;
    dm.set_property(mesh, n::HasSkinnedMesh, Variant::Bool(true))?;
    dm.set_property(mesh, n::Size, Variant::Vector3(Vector3::new(vx, vy, vz)))?;
    dm.set_property(mesh, n::Color, Variant::Color3(Color3::new(r, g, b)))?;
    dm.set_property(mesh, n::CFrame, Variant::CFrame(cf))?;
    for flag in [n::Anchored, n::Massless] {
        dm.set_property(mesh, flag, Variant::Bool(true))?;
    }
    for flag in [n::CanCollide, n::CanQuery, n::CanTouch] {
        dm.set_property(mesh, flag, Variant::Bool(false))?;
    }
    dm.set_attribute(
        mesh,
        &CONFIG.role_attribute,
        Some(Variant::String(CONFIG.visual_role.clone())),
    );
    dm.set_parent(mesh, Some(model))?;
    let mut parents = HashMap::from([("", mesh)]);
    for row in &rig.bone {
        let id = dm.create(n::Bone)?;
        dm.set_property(id, n::Name, Variant::String(row.name.clone()))?;
        dm.set_attribute(
            id,
            &CONFIG.part_attribute,
            Some(Variant::String(row.part.clone())),
        );
        let parent = *parents.get(row.parent.as_str()).ok_or_else(|| {
            DomError::Rig(format!("bone {} has no parent {:?}", row.name, row.parent))
        })?;
        dm.set_parent(id, Some(parent))?;
        parents.insert(row.name.as_str(), id);
    }
    Ok((model, humanoid))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rig(bones: &str) -> String {
        format!("source='a.glb'\nskin='s'\nmesh='m'\n{bones}")
    }
    fn bone(name: &str, parent: &str) -> String {
        format!("[[bone]]\nname='{name}'\nparent='{parent}'\npart='p'\n")
    }

    #[test]
    fn the_default_rig_is_a_valid_tree() {
        assert!(RIG.validate().is_ok());
    }

    #[test]
    fn malformed_topology_is_a_diagnostic_and_not_a_panic() {
        let cases = [
            (
                "missing parent",
                bone("a", "") + &bone("b", "ghost"),
                "ghost",
            ),
            (
                "cycle",
                bone("a", "b") + &bone("b", "a"),
                "not listed before",
            ),
            ("self parent", bone("a", "a"), "not listed before"),
            ("duplicate", bone("a", "") + &bone("a", ""), "twice"),
            ("unnamed", bone("", ""), "no name"),
            ("no bones", String::new(), "no bones"),
        ];
        for (label, bones, expect) in cases {
            let text = rig(&bones);
            let err = Rig::parse(&text).unwrap_err();
            assert!(err.contains(expect), "{label}: {err}");
            let table: Rig = toml::from_str(&text).unwrap();
            let mut dm = DataModel::new(sentez_reflection::embedded());
            let before = dm.len();
            let err = mannequin_with(&mut dm, CFrame::IDENTITY, &table).unwrap_err();
            assert!(matches!(err, DomError::Rig(_)), "{label}");
            assert_eq!(dm.len(), before, "{label}: nothing is created");
        }
        assert!(Rig::parse("source = 1").unwrap_err().contains("rig.toml"));
    }

    #[test]
    fn a_valid_custom_rig_builds_its_bones_in_order() {
        let table = Rig::parse(&rig(&(bone("a", "") + &bone("b", "a")))).unwrap();
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let (model, _) = mannequin_with(&mut dm, CFrame::IDENTITY, &table).unwrap();
        let bones = dm
            .descendants(model)
            .into_iter()
            .filter(|&i| dm.is_a(i, n::Bone))
            .count();
        assert_eq!(bones, 2);
    }
}

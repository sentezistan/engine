//! Shared default character contract for Play and scene extraction.
use crate::{DataModel, DomError};
use sentez_types::{names as n, CFrame, Color3, InstanceId, Variant, Vector3};
use serde::Deserialize;
use std::{collections::HashMap, sync::LazyLock};

#[derive(Deserialize)]
pub struct Character {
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
#[derive(Deserialize)]
pub struct Rig {
    pub source: String,
    pub skin: String,
    pub mesh: String,
    pub bone: Vec<Bone>,
}
#[derive(Deserialize)]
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
pub static RIG: LazyLock<Rig> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/characters/default/rig.toml")).expect("default rig")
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
    dm.set_property(mesh, n::MeshId, Variant::Content(RIG.source.clone()))?;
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
    for row in &RIG.bone {
        let id = dm.create(n::Bone)?;
        dm.set_property(id, n::Name, Variant::String(row.name.clone()))?;
        dm.set_attribute(
            id,
            &CONFIG.part_attribute,
            Some(Variant::String(row.part.clone())),
        );
        dm.set_parent(id, Some(parents[row.parent.as_str()]))?;
        parents.insert(row.name.as_str(), id);
    }
    Ok((model, humanoid))
}

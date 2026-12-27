//! The drawn character is the skinned `MeshPart` in the DOM; its properties drive the draw.

use sentez_dom::{
    character::{mannequin, CONFIG, RIG},
    DataModel,
};
use sentez_render::{character_natural_size, extract, pick::pick, Scene};
use sentez_types::{names as n, CFrame, Color3, InstanceId, Variant, Vector3};

fn world() -> (DataModel, InstanceId, InstanceId) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let (model, _) = mannequin(&mut dm, CFrame::IDENTITY).unwrap();
    let ws = dm.get_service(n::Workspace).unwrap();
    dm.set_parent(model, Some(ws)).unwrap();
    let mesh = dm
        .find_first_child(model, &CONFIG.visual_name, false)
        .unwrap();
    (dm, model, mesh)
}

fn palette_sum(scene: &Scene) -> f32 {
    scene.skinned[0]
        .palette
        .iter()
        .map(|m| m.to_cols_array().iter().sum::<f32>())
        .sum()
}

#[test]
fn visual_size_in_data_matches_the_asset() {
    let natural = character_natural_size().unwrap();
    let (x, y, z) = CONFIG.visual_size;
    for (data, asset) in [(x, natural.x), (y, natural.y), (z, natural.z)] {
        assert!((data - asset).abs() <= asset * 0.005, "{data} vs {asset}");
    }
    assert_eq!(CONFIG.facing_degrees % 180.0, 0.0);
}

#[test]
fn tree_shows_collider_visual_and_bone_ownership() {
    let (dm, model, mesh) = world();
    let root = dm
        .find_first_child(model, &CONFIG.root_name, false)
        .unwrap();
    assert!(dm.is_a(mesh, n::MeshPart));
    let role = |id| dm.attribute(id, &CONFIG.role_attribute).cloned();
    assert_eq!(
        role(root),
        Some(Variant::String(CONFIG.collider_role.clone()))
    );
    assert_eq!(
        role(mesh),
        Some(Variant::String(CONFIG.visual_role.clone()))
    );
    let bones = |owner| {
        dm.descendants(owner)
            .into_iter()
            .filter(|b| dm.is_a(*b, n::Bone))
            .count()
    };
    assert_eq!(bones(mesh), RIG.bone.len());
    assert_eq!(bones(root), 0);
    assert_eq!(
        dm.property(mesh, n::MeshId).unwrap().as_str(),
        Some(RIG.source.as_str())
    );
    let size = dm.property(mesh, n::Size).unwrap().as_vector3().unwrap();
    let collider = dm.property(root, n::Size).unwrap().as_vector3().unwrap();
    assert_ne!(size, collider);
}

#[test]
fn property_changes_reach_the_render_input() {
    let (mut dm, _, mesh) = world();
    let base = extract(&dm);
    assert_eq!(base.skinned.len(), 1);
    assert_eq!(base.skinned[0].id, mesh);
    assert_eq!(base.proxies.len(), 1);
    let key = base.skinned[0].asset.key;
    let sum = palette_sum(&base);

    let size = dm.property(mesh, n::Size).unwrap().as_vector3().unwrap();
    dm.set_property(mesh, n::Size, Variant::Vector3(size * 2.0))
        .unwrap();
    assert_ne!(palette_sum(&extract(&dm)), sum);
    dm.set_property(mesh, n::Size, Variant::Vector3(size))
        .unwrap();
    assert_eq!(palette_sum(&extract(&dm)), sum);

    dm.set_property(mesh, n::Transparency, Variant::Float(0.5))
        .unwrap();
    let faded = extract(&dm);
    assert_eq!(faded.skinned[0].opacity, 0.5);
    assert_eq!(faded.proxies[0].transparency, 0.5);
    dm.set_property(mesh, n::Transparency, Variant::Float(0.0))
        .unwrap();

    dm.set_property(mesh, n::Color, Variant::Color3(Color3::new(1.0, 0.0, 0.0)))
        .unwrap();
    let red = extract(&dm);
    assert!(std::sync::Arc::ptr_eq(
        &base.skinned[0].asset,
        &red.skinned[0].asset
    ));
    assert_eq!(red.skinned[0].tint, sentez_types::glam::Vec3::X);
    dm.set_property(mesh, n::Color, Variant::Color3(Color3::new(1.0, 1.0, 1.0)))
        .unwrap();
    assert_eq!(extract(&dm).skinned[0].asset.key, key);

    let moved = CFrame::from_position(Vector3::new(5.0, 0.0, 0.0));
    dm.set_property(mesh, n::CFrame, Variant::CFrame(moved))
        .unwrap();
    assert_ne!(palette_sum(&extract(&dm)), sum);
}

#[test]
fn hidden_or_deleted_mesh_stops_drawing() {
    let (mut dm, _, mesh) = world();
    dm.set_property(mesh, n::Transparency, Variant::Float(1.0))
        .unwrap();
    let hidden = extract(&dm);
    assert!(hidden.skinned.is_empty() && hidden.proxies.is_empty());
    dm.set_property(mesh, n::Transparency, Variant::Float(0.0))
        .unwrap();
    assert_eq!(extract(&dm).skinned.len(), 1);
    dm.destroy(mesh);
    let gone = extract(&dm);
    assert!(gone.skinned.is_empty() && gone.proxies.is_empty() && gone.parts.is_empty());
}

#[test]
fn only_the_meshs_own_local_modifier_fades_it() {
    let (mut dm, model, mesh) = world();
    let root = dm
        .find_first_child(model, &CONFIG.root_name, false)
        .unwrap();
    dm.set_property(root, n::LocalTransparencyModifier, Variant::Float(0.5))
        .unwrap();
    assert_eq!(extract(&dm).skinned[0].opacity, 1.0);
    dm.set_property(mesh, n::LocalTransparencyModifier, Variant::Float(0.25))
        .unwrap();
    assert_eq!(extract(&dm).skinned[0].opacity, 0.75);
}

#[test]
fn cpu_pick_hits_the_mesh_object() {
    let (dm, _, mesh) = world();
    let scene = extract(&dm);
    assert!(scene.parts.is_empty());
    let ray = sentez_render::camera::Ray {
        origin: sentez_types::glam::Vec3::new(0.0, 0.0, 30.0),
        dir: sentez_types::glam::Vec3::new(0.0, 0.0, -1.0),
    };
    assert_eq!(pick(&scene, ray).map(|h| h.0), Some(mesh));
}

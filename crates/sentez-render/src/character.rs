//! Convert the runtime skeleton into a draw sharing one imported mesh.
use crate::skinned::{SkinnedAsset, SkinnedDraw};
use sentez_dom::{
    character::{CONFIG, RIG},
    DataModel,
};
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::{
    glam::{Mat4, Quat, Vec3},
    names as n, InstanceId, Variant,
};
use std::sync::{Arc, LazyLock};

static ASSET: LazyLock<Arc<SkinnedAsset>> = LazyLock::new(|| {
    let model = FormatRegistry::embedded()
        .import(
            &RIG.source,
            include_bytes!(env!("SENTEZ_CHARACTER")),
            &ImportContext::default(),
        )
        .expect("default character asset");
    let skin = model
        .skins
        .iter()
        .position(|s| s.name == RIG.skin)
        .expect("configured character skin");
    let asset = SkinnedAsset::from_model(&model, skin).expect("character mesh");
    assert!(RIG.bone.iter().all(|b| asset.node_index(&b.name).is_some()));
    Arc::new(asset)
});

pub fn extract(dm: &DataModel, id: InstanceId) -> Option<SkinnedDraw> {
    let Variant::String(source) = dm.attribute(id, &CONFIG.source_attribute)? else {
        return None;
    };
    if source != &RIG.source {
        return None;
    }
    let cf = dm.property(id, n::CFrame)?.as_cframe()?;
    let asset = ASSET.clone();
    let scale = CONFIG.height / (asset.bind_max.y - asset.bind_min.y);
    let origin = Mat4::from(cf.to_affine())
        * Mat4::from_rotation_y(CONFIG.facing_degrees.to_radians())
        * Mat4::from_scale(Vec3::splat(scale))
        * Mat4::from_translation(-Vec3::Y * (asset.bind_min.y + asset.bind_max.y) / 2.0);
    let mut locals = asset.rest_locals().to_vec();
    for bone in dm.descendants(id) {
        if !dm.is_a(bone, n::Bone) {
            continue;
        }
        if let (Some(i), Some(Variant::CFrame(delta))) = (
            asset.node_index(dm.name(bone)),
            dm.property(bone, n::Transform),
        ) {
            let local = &mut locals[i];
            local.translation += local.rotation * delta.position.to_glam() / scale;
            local.rotation *= Quat::from_mat3(&delta.rotation);
        }
    }
    Some(SkinnedDraw {
        id,
        palette: asset.palette(origin, &locals),
        asset,
    })
}

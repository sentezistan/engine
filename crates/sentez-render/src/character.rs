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
use std::hash::{Hash, Hasher};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};

pub(crate) fn load() -> (sentez_import::ImportedModel, SkinnedAsset) {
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
    (model, asset)
}

static ASSET: LazyLock<Arc<SkinnedAsset>> = LazyLock::new(|| Arc::new(load().1));

/// Per-axis studs per model unit, from the mesh object's `Size` against the bind-pose extent.
pub(crate) fn scale_of(asset: &SkinnedAsset, size: Vec3) -> Vec3 {
    size / (asset.bind_max - asset.bind_min)
}

/// Uniform studs per model unit at the configured character height (clip export).
pub(crate) fn height_scale(asset: &SkinnedAsset) -> f32 {
    CONFIG.height / (asset.bind_max.y - asset.bind_min.y)
}

/// Bind-pose extent of the default asset at the configured character height, in studs.
pub fn natural_size() -> Vec3 {
    let asset = ASSET.clone();
    let extent = asset.bind_max - asset.bind_min;
    extent * (CONFIG.height / extent.y)
}

fn tinted(asset: &Arc<SkinnedAsset>, tint: Vec3) -> Arc<SkinnedAsset> {
    if tint == Vec3::ONE {
        return asset.clone();
    }
    static CACHE: LazyLock<Mutex<HashMap<Vec<u32>, Arc<SkinnedAsset>>>> =
        LazyLock::new(Default::default);
    let key = tint
        .to_array()
        .map(f32::to_bits)
        .into_iter()
        .collect::<Vec<_>>();
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if cache.len() >= CONFIG.tint_cache && !cache.contains_key(&key) {
        cache.clear();
    }
    cache
        .entry(key.clone())
        .or_insert_with(|| {
            let mut copy = (**asset).clone();
            let mut h = std::collections::hash_map::DefaultHasher::new();
            (asset.key, key).hash(&mut h);
            copy.key = h.finish();
            for v in &mut copy.vertices {
                v.color = (v.color.truncate() * tint).extend(v.color.w);
            }
            Arc::new(copy)
        })
        .clone()
}

/// Draw for a skinned `MeshPart`; every input comes from that object and its bones.
pub fn extract(dm: &DataModel, id: InstanceId) -> Option<SkinnedDraw> {
    if !sentez_dom::character::skinned_mesh(dm, id) {
        return None;
    }
    let cf = dm.property(id, n::CFrame)?.as_cframe()?;
    let size = dm.property(id, n::Size)?.as_vector3()?.to_glam();
    let asset = ASSET.clone();
    let scale = scale_of(&asset, size);
    let origin = Mat4::from(cf.to_affine())
        * Mat4::from_rotation_y(CONFIG.facing_degrees.to_radians())
        * Mat4::from_scale(scale)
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
            local.translation += local.rotation * delta.position.to_glam() / scale.y;
            local.rotation *= Quat::from_mat3(&delta.rotation);
        }
    }
    let number = |part: InstanceId, name: &str| {
        dm.property(part, name)
            .and_then(|v| v.as_f64())
            .unwrap_or_default()
    };
    let primary = dm
        .parent(id)
        .and_then(|m| match dm.property(m, n::PrimaryPart) {
            Some(Variant::Ref(Some(p))) => Some(p),
            _ => None,
        });
    let fade = number(id, n::LocalTransparencyModifier).max(
        primary
            .map(|p| number(p, n::LocalTransparencyModifier))
            .unwrap_or_default(),
    );
    let opacity = ((1.0 - number(id, n::Transparency)) * (1.0 - fade)) as f32;
    if opacity <= 0.0 {
        return None;
    }
    let tint = dm.property(id, n::Color)?.as_color3()?;
    Some(SkinnedDraw {
        opacity: opacity.clamp(0., 1.),
        id,
        palette: asset.palette(origin, &locals),
        asset: tinted(&asset, Vec3::new(tint.r, tint.g, tint.b)),
    })
}

//! Convert the runtime skeleton into a draw sharing one imported mesh.
use crate::skinned::{SkinnedAsset, SkinnedDraw};
use sentez_dom::{
    character::{Rig, CONFIG, RIG},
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

pub(crate) const CHARACTER_BYTES: &[u8] = include_bytes!(env!("SENTEZ_CHARACTER"));

/// Imports `bytes` and binds `rig` to it; a rig that does not match the asset is an error.
pub(crate) fn build(
    rig: &Rig,
    bytes: &[u8],
) -> Result<(sentez_import::ImportedModel, SkinnedAsset), String> {
    rig.validate()?;
    let model = FormatRegistry::embedded()
        .import(&rig.source, bytes, &ImportContext::default())
        .map_err(|e| format!("character asset {}: {e}", rig.source))?;
    let skin = model
        .skins
        .iter()
        .position(|s| s.name == rig.skin)
        .ok_or_else(|| format!("character asset has no skin {:?}", rig.skin))?;
    let asset = SkinnedAsset::from_model(&model, skin)?;
    if let Some(bone) = rig
        .bone
        .iter()
        .find(|b| asset.node_index(&b.name).is_none())
    {
        return Err(format!("character asset has no bone {:?}", bone.name));
    }
    Ok((model, asset))
}

/// The embedded default character for offline tools; the runtime path reports the same error through `ASSET`.
pub(crate) fn load() -> Result<(sentez_import::ImportedModel, SkinnedAsset), String> {
    build(&RIG, CHARACTER_BYTES).map_err(|e| format!("default character: {e}"))
}

static ASSET: LazyLock<Result<Arc<SkinnedAsset>, String>> =
    LazyLock::new(|| build(&RIG, CHARACTER_BYTES).map(|(_, asset)| Arc::new(asset)));

/// The default character asset, or why it cannot be used.
pub fn asset_status() -> Result<(), String> {
    ASSET.as_ref().map(|_| ()).map_err(Clone::clone)
}

/// Per-axis studs per model unit, from the mesh object's `Size` against the bind-pose extent.
pub(crate) fn scale_of(asset: &SkinnedAsset, size: Vec3) -> Vec3 {
    size / (asset.bind_max - asset.bind_min)
}

/// Uniform studs per model unit at the configured character height (clip export).
pub(crate) fn height_scale(asset: &SkinnedAsset) -> f32 {
    CONFIG.height / (asset.bind_max.y - asset.bind_min.y)
}

/// Bind-pose extent of the default asset at the configured character height, in studs.
pub fn natural_size() -> Option<Vec3> {
    let asset = ASSET.as_ref().ok()?;
    let extent = asset.bind_max - asset.bind_min;
    Some(extent * (CONFIG.height / extent.y))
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
    let asset = ASSET.as_ref().ok()?.clone();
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

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = include_str!("../../../data/characters/default/rig.toml");

    #[test]
    fn the_default_rig_binds_to_the_embedded_asset() {
        assert!(build(&RIG, CHARACTER_BYTES).is_ok());
        assert!(asset_status().is_ok());
        assert!(natural_size().is_some());
    }

    #[test]
    fn a_rig_that_does_not_match_the_asset_is_an_error() {
        let skin = TABLE.replacen(&format!("skin = \"{}\"", RIG.skin), "skin = \"Missing\"", 1);
        let ghost =
            format!("{TABLE}\n[[bone]]\nname = \"ghost\"\nparent = \"root\"\npart = \"p\"\n");
        for (label, text, expect) in [("skin", skin, "no skin"), ("bone", ghost, "no bone")] {
            let rig = Rig::parse(&text).unwrap();
            let err = build(&rig, CHARACTER_BYTES).unwrap_err();
            assert!(err.contains(expect), "{label}: {err}");
        }
    }

    #[test]
    fn broken_topology_and_bytes_are_errors() {
        let orphan: Rig =
            toml::from_str(&TABLE.replacen("parent = \"root\"", "parent = \"nobody\"", 1)).unwrap();
        assert!(build(&orphan, CHARACTER_BYTES)
            .unwrap_err()
            .contains("nobody"));
        assert!(build(&RIG, b"not a glb").is_err());
    }
}

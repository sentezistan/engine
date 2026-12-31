//! Embedded starter rig and offline export settings.
use crate::mesh_part::MeshSource;
use crate::skinned::SkinnedAsset;
use sentez_dom::character::{Rig, CONFIG, RIG};
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::glam::Vec3;
use std::sync::{Arc, LazyLock};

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

pub(crate) static ASSET: LazyLock<Result<Arc<SkinnedAsset>, String>> =
    LazyLock::new(|| build(&RIG, CHARACTER_BYTES).map(|(_, asset)| Arc::new(asset)));

pub(crate) fn source(content: &str) -> Option<MeshSource> {
    if content != RIG.source {
        return None;
    }
    Some(MeshSource {
        asset: ASSET.as_ref().ok()?.clone(),
        facing: CONFIG.facing_degrees.to_radians(),
    })
}

/// The default character asset, or why it cannot be used.
pub fn asset_status() -> Result<(), String> {
    ASSET.as_ref().map(|_| ()).map_err(Clone::clone)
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

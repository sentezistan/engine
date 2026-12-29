//! Describe cached source images by usage without decoding them on the UI thread.
use super::{stamp, MESHES};
use std::{collections::BTreeSet, path::Path};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum MapKind {
    Color,
    Normal,
    MetallicRoughness,
}

pub fn cached_material_maps(root: &Path, id: &str) -> Vec<(MapKind, usize, u32, u32)> {
    let Some(key) = sentez_types::asset_id::project_file(root, id).and_then(|p| stamp(&p)) else {
        return Vec::new();
    };
    let asset = {
        let cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
        let Some((Ok(asset), _, _)) = cache.get(&key) else {
            return Vec::new();
        };
        asset.clone()
    };
    let mut uses = BTreeSet::new();
    for (_, maps) in &asset.surfaces {
        for (kind, index) in [
            (MapKind::Color, maps.color),
            (MapKind::Normal, maps.normal),
            (MapKind::MetallicRoughness, maps.metallic_roughness),
        ] {
            if let Some(slot) = index {
                uses.insert((kind, slot));
            }
        }
    }
    uses.into_iter()
        .filter_map(|(kind, slot)| {
            let image = asset.images.get(&slot)?;
            Some((kind, slot, image.width(), image.height()))
        })
        .collect()
}

pub fn cached_color_maps(root: &Path, id: &str) -> Vec<(usize, u32, u32)> {
    cached_material_maps(root, id)
        .into_iter()
        .filter_map(|(kind, slot, w, h)| (kind == MapKind::Color).then_some((slot, w, h)))
        .collect()
}

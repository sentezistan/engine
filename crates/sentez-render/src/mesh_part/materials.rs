//! Describe cached source images by usage without decoding them on the UI thread.
use super::cache::cached_asset;
use std::{collections::BTreeSet, path::Path};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum MapKind {
    Color,
    Normal,
    MetallicRoughness,
}

pub fn cached_material_maps(root: &Path, id: &str) -> Vec<(MapKind, usize, u32, u32)> {
    let Some(asset) = cached_asset(root, id) else {
        return Vec::new();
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

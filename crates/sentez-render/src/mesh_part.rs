//! `MeshPart`: the model its `MeshId` names.

use std::path::Path;
use std::sync::Arc;

use crate::character::ASSET;
use crate::skinned::SkinnedAsset;
use sentez_dom::character::RIG;
use sentez_dom::DataModel;
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::{names as n, InstanceId};
use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{LazyLock, Mutex},
    time::SystemTime,
};

/// The model behind a `MeshPart`'s `MeshId`, decided by the file's own skin data.
/// The flag says whether it is the embedded default character.
pub(crate) fn asset_for(
    dm: &DataModel,
    id: InstanceId,
    assets: Option<&Path>,
) -> Option<(Arc<SkinnedAsset>, bool)> {
    if !dm.is_a(id, n::MeshPart) {
        return None;
    }
    let content = dm.property(id, n::MeshId)?;
    let content = content.as_str()?;
    if content == RIG.source {
        return Some((ASSET.as_ref().ok()?.clone(), true));
    }
    Some((project_asset(content, assets)?, false))
}

type Stamp = (PathBuf, Option<SystemTime>, u64);
type MeshCache = HashMap<Stamp, Option<Arc<SkinnedAsset>>>;
static MESHES: LazyLock<Mutex<MeshCache>> = LazyLock::new(Default::default);
static FORMATS: LazyLock<FormatRegistry> = LazyLock::new(FormatRegistry::embedded);

pub fn mesh_byte_limit() -> usize {
    FORMATS.limits.max_file_bytes
}

pub fn prepare_mesh(name: &str, bytes: &[u8]) -> Option<Arc<SkinnedAsset>> {
    let model = FORMATS
        .import(name, bytes, &ImportContext::default())
        .ok()?;
    match model.nodes.iter().find_map(|n| n.mesh.and(n.skin)) {
        Some(skin) => SkinnedAsset::from_model(&model, skin).ok(),
        None => SkinnedAsset::rigid(&model, FORMATS.limits.max_vertices),
    }
    .map(Arc::new)
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    Some((path.to_owned(), meta.modified().ok(), meta.len()))
}
fn remember(key: Stamp, asset: Option<Arc<SkinnedAsset>>) {
    let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|k, _| k.0 != key.0);
    cache.insert(key, asset);
}
pub fn cache_mesh(path: &Path, asset: Arc<SkinnedAsset>) {
    if let Some(key) = stamp(path) {
        remember(key, Some(asset));
    }
}
pub(crate) fn project_asset(content: &str, assets: Option<&Path>) -> Option<Arc<SkinnedAsset>> {
    let path = sentez_types::asset_id::project_file(assets?, content)?;
    let key = stamp(&path)?;
    if key.2 > mesh_byte_limit() as u64 {
        return None;
    }
    if let Some(hit) = MESHES
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(&key)
        .cloned()
    {
        return hit;
    }
    let asset = prepare_mesh(path.file_name()?.to_str()?, &std::fs::read(&path).ok()?);
    remember(key, asset.clone());
    asset
}

/// Natural size before fitting the geometry to a part.
pub fn mesh_extent(root: &Path, id: &str) -> Option<sentez_types::glam::Vec3> {
    let asset = project_asset(id, Some(root))?;
    Some(asset.bind_max - asset.bind_min)
}

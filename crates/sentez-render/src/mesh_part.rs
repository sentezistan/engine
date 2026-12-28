//! `MeshPart`: the model its `MeshId` names.

use std::path::Path;
use std::sync::Arc;

use crate::character::ASSET;
use crate::skinned::{SkinnedAsset, SkinnedDraw};
use sentez_dom::character::RIG;
use sentez_dom::DataModel;
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::glam::{Mat4, Vec3};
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
#[derive(serde::Deserialize)]
pub(crate) struct Policy {
    pub leaf_triangles: usize,
    pub cpu_bytes: usize,
    pub gpu_bytes: usize,
    pub entries: usize,
    pub refresh_ms: u64,
    pub poll_ms: u64,
}
pub(crate) static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/config/engine/mesh_cache.toml")).unwrap()
});
type MeshCache = HashMap<Stamp, (Option<Arc<SkinnedAsset>>, std::time::Instant, usize)>;
static MESHES: LazyLock<Mutex<MeshCache>> = LazyLock::new(Default::default);
static FORMATS: LazyLock<FormatRegistry> = LazyLock::new(FormatRegistry::embedded);

pub fn mesh_byte_limit() -> usize {
    FORMATS.limits.max_file_bytes
}

pub fn unitless_model(name: &str) -> bool {
    FORMATS.format_for(name).is_some_and(|f| f.unitless)
}
pub fn model_extensions() -> impl Iterator<Item = &'static str> {
    FORMATS.extensions()
}

pub fn prepare_mesh(name: &str, bytes: &[u8]) -> Result<Arc<SkinnedAsset>, String> {
    let model = FORMATS
        .import(name, bytes, &ImportContext::default())
        .map_err(|e| e.to_string())?;
    SkinnedAsset::scene(&model, &FORMATS.limits).map(Arc::new)
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    Some((path.to_owned(), meta.modified().ok(), meta.len()))
}
fn remember(key: Stamp, asset: Option<Arc<SkinnedAsset>>) {
    let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|k, _| k.0 != key.0);
    let bytes = asset.as_ref().map_or(0, |a| a.bytes());
    cache.insert(key, (asset, std::time::Instant::now(), bytes));
    let mut total = cache.values().map(|v| v.2).sum::<usize>();
    while cache.len() > POLICY.entries || total > POLICY.cpu_bytes {
        let Some(old) = cache
            .iter()
            .filter(|(_, v)| v.0.as_ref().is_none_or(|a| Arc::strong_count(a) == 1))
            .min_by_key(|(_, v)| v.1)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        total -= cache.remove(&old).unwrap().2;
    }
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
        .get_mut(&key)
        .map(|v| {
            v.1 = std::time::Instant::now();
            v.0.clone()
        })
    {
        return hit;
    }
    let asset = prepare_mesh(path.file_name()?.to_str()?, &std::fs::read(&path).ok()?).ok();
    remember(key, asset.clone());
    asset
}

/// Natural size before fitting the geometry to a part.
pub fn mesh_extent(root: &Path, id: &str) -> Option<sentez_types::glam::Vec3> {
    let asset = project_asset(id, Some(root))?;
    Some(asset.bind_max - asset.bind_min)
}

pub(crate) fn draw_model(
    dm: &DataModel,
    id: InstanceId,
    model: (Arc<SkinnedAsset>, bool),
) -> Option<SkinnedDraw> {
    let (asset, palette) = if model.0.rigid {
        let asset = model.0;
        let cf = dm.property(id, n::CFrame)?.as_cframe()?;
        let size = dm.property(id, n::Size)?.as_vector3()?.to_glam();
        let matrix =
            Mat4::from(cf.to_affine()) * Mat4::from_scale(crate::character::scale_of(&asset, size));
        (asset, crate::skinned::DrawTransform::Rigid(matrix))
    } else {
        let pose = crate::character::pose_model(dm, id, model)?;
        let palette = pose.asset.palette(pose.origin, &pose.locals);
        (pose.asset, crate::skinned::DrawTransform::Joints(palette))
    };
    let number = |part: InstanceId, name: &str| {
        dm.property(part, name)
            .and_then(|v| v.as_f64())
            .unwrap_or_default()
    };
    let fade = number(id, n::LocalTransparencyModifier);
    let opacity = ((1.0 - number(id, n::Transparency)) * (1.0 - fade)) as f32;
    if opacity <= 0.0 {
        return None;
    }
    let tint = dm.property(id, n::Color)?.as_color3()?;
    Some(SkinnedDraw {
        opacity: opacity.clamp(0., 1.),
        id,
        palette,
        asset,
        tint: Vec3::new(tint.r, tint.g, tint.b),
    })
}

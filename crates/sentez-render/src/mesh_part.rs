//! `MeshPart`: the model its `MeshId` names.

mod collision;
mod materials;
pub use materials::{cached_color_maps, cached_material_maps, MapKind};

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
    collision_grids: Vec<u32>,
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
type MeshResult = Result<Arc<SkinnedAsset>, String>;
type MeshCache = HashMap<Stamp, (MeshResult, std::time::Instant, usize)>;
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
    decode_mesh(name, bytes, ImportContext::default())
}

/// Resolve model dependencies only inside the destination project folder.
pub fn prepare_project_mesh(dir: &Path, name: &str, bytes: &[u8]) -> MeshResult {
    use sentez_types::asset_id::{project_file, project_prefix};
    use std::cell::Cell;
    use std::io::Read;
    let remaining = Cell::new(mesh_byte_limit().saturating_sub(bytes.len()));
    let resolve = |uri: &str| {
        let relative = uri.trim_start_matches("./");
        let path = project_file(dir, &format!("{}{relative}", project_prefix()))?;
        let file = std::fs::File::open(path).ok()?;
        let budget = remaining.get();
        if file.metadata().ok()?.len() > budget as u64 {
            return None;
        }
        let mut data = Vec::new();
        file.take(budget as u64 + 1).read_to_end(&mut data).ok()?;
        remaining.set(budget.checked_sub(data.len())?);
        Some(data)
    };
    decode_mesh(
        name,
        bytes,
        ImportContext {
            resolver: Some(&resolve),
        },
    )
}

fn decode_mesh(name: &str, bytes: &[u8], context: ImportContext<'_>) -> MeshResult {
    let model = FORMATS
        .import(name, bytes, &context)
        .map_err(|e| e.to_string())?;
    SkinnedAsset::scene(&model, &FORMATS.limits).map(Arc::new)
}

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    Some((path.to_owned(), meta.modified().ok(), meta.len()))
}
fn remember(key: Stamp, asset: MeshResult) {
    let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|k, _| k.0 != key.0);
    let bytes = asset.as_ref().map_or(0, |a| a.bytes());
    cache.insert(key, (asset, std::time::Instant::now(), bytes));
    let mut total = cache.values().map(|v| v.2).sum::<usize>();
    while cache.len() > POLICY.entries || total > POLICY.cpu_bytes {
        let Some(old) = cache
            .iter()
            .filter(|(_, v)| v.0.as_ref().map_or(true, |a| Arc::strong_count(a) == 1))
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
        remember(key, Ok(asset));
    }
}
pub(crate) fn project_asset(content: &str, assets: Option<&Path>) -> Option<Arc<SkinnedAsset>> {
    load_project_asset(assets?, content).ok()
}

fn load_project_asset(root: &Path, content: &str) -> MeshResult {
    let missing = || {
        format!(
            "{} {content}",
            sentez_types::text::get("studio_assets.missing_model")
        )
    };
    let path = sentez_types::asset_id::project_file(root, content).ok_or_else(missing)?;
    let key = stamp(&path).ok_or_else(missing)?;
    if key.2 > mesh_byte_limit() as u64 {
        return Err(sentez_import::ImportError::TooLarge {
            size: key.2 as usize,
            limit: mesh_byte_limit(),
        }
        .to_string());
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
    let asset = prepare_project_mesh(
        path.parent().ok_or_else(missing)?,
        path.file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(missing)?,
        &std::fs::read(&path).map_err(|e| e.to_string())?,
    );
    remember(key, asset.clone());
    asset
}

/// Natural size before fitting the geometry to a part.
pub fn mesh_extent(root: &Path, id: &str) -> Result<sentez_types::glam::Vec3, String> {
    mesh_details(root, id).map(|(extent, _)| extent)
}

/// Natural extent and presence of embedded color maps from the same validated asset.
pub fn mesh_details(root: &Path, id: &str) -> Result<(Vec3, bool), String> {
    let asset = load_project_asset(root, id)?;
    Ok((asset.bind_max - asset.bind_min, !asset.images.is_empty()))
}

/// Rigid collision points use the same pivot and per-axis scale as the draw call.
pub fn mesh_collision_points(
    root: &Path,
    content: &str,
    size: sentez_types::Vector3,
    limit: usize,
    index_limit: usize,
) -> Option<sentez_types::spatial::CollisionMesh> {
    let asset = project_asset(content, Some(root))?;
    if !asset.rigid || limit == 0 {
        return None;
    }
    let scale = crate::character::scale_of(&asset, size.to_glam());
    let dense = asset.vertices.len() > limit;
    if index_limit > 0 && (dense || asset.indices.len() > index_limit) {
        if let Some(mesh) = collision::compact(&asset, scale, limit, index_limit) {
            return Some(mesh);
        }
    }
    let mut vertices = Vec::with_capacity(asset.vertices.len().min(limit));
    if dense {
        collision::extrema(&asset, scale, &mut vertices);
    }
    let remaining = limit.checked_sub(vertices.len())?;
    if remaining != 0 {
        let stride = asset.vertices.len().div_ceil(remaining).max(1);
        vertices.extend(
            asset
                .vertices
                .iter()
                .step_by(stride)
                .map(|v| sentez_types::Vector3::from_glam(v.position * scale)),
        );
    }
    // Triangle offsets are valid only for the complete vertex buffer.
    let indices = if !dense && asset.indices.len() <= index_limit {
        asset.indices.clone()
    } else {
        Vec::new()
    };
    Some(sentez_types::spatial::CollisionMesh { vertices, indices })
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
    let (factor, color_map, pbr_maps) = crate::surface_appearance::material(dm, id);
    Some(SkinnedDraw {
        pbr_maps,
        color_map,
        cast_shadow: crate::scene::cast_shadow(dm, id),
        double_sided: dm
            .property(id, n::DoubleSided)
            .and_then(|v| v.as_bool())
            .unwrap_or_default(),
        opacity: opacity.clamp(0., 1.),
        id,
        palette,
        asset,
        tint: Vec3::new(tint.r, tint.g, tint.b) * factor,
    })
}

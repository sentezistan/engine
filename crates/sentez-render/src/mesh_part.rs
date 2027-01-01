//! `MeshPart`: the model its `MeshId` names.

mod cache;
mod collision;
mod materials;
use cache::load_project_asset;
pub use cache::{cache_mesh, prepare_project_import, prepare_project_mesh, PreparedMesh};
pub use materials::{cached_color_maps, cached_material_maps, MapKind};

use std::path::Path;
use std::sync::Arc;

use crate::mesh_pose;
use crate::skinned::{SkinnedAsset, SkinnedDraw};
use sentez_dom::DataModel;
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::glam::{Mat4, Vec3};
use sentez_types::{names as n, InstanceId};
use std::collections::HashMap;
use std::sync::LazyLock;

pub(crate) struct MeshSource {
    pub(crate) asset: Arc<SkinnedAsset>,
    pub(crate) facing: f32,
}

impl MeshSource {
    pub(crate) fn project(asset: Arc<SkinnedAsset>) -> Self {
        Self { asset, facing: 0.0 }
    }
}

pub(crate) fn asset_for(
    dm: &DataModel,
    id: InstanceId,
    assets: Option<&Path>,
) -> Option<MeshSource> {
    if !dm.is_a(id, n::MeshPart) {
        return None;
    }
    let content = dm.property(id, n::MeshId)?;
    let content = content.as_str()?;
    crate::character::source(content)
        .or_else(|| project_asset(content, assets).map(MeshSource::project))
}

#[derive(serde::Deserialize)]
pub(crate) struct Policy {
    collision_grids: Vec<u32>,
    pub leaf_triangles: usize,
    pub cpu_bytes: usize,
    pub image_cpu_bytes: usize,
    pub gpu_bytes: usize,
    pub entries: usize,
    pub refresh_ms: u64,
    pub poll_ms: u64,
}
pub(crate) static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/config/engine/mesh_cache.toml")).unwrap()
});
type MeshResult = Result<Arc<SkinnedAsset>, String>;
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

fn decode_mesh(name: &str, bytes: &[u8], context: ImportContext<'_>) -> MeshResult {
    let model = FORMATS
        .import(name, bytes, &context)
        .map_err(|e| e.to_string())?;
    SkinnedAsset::scene(&model, &FORMATS.limits).map(Arc::new)
}

pub(crate) fn project_asset(content: &str, assets: Option<&Path>) -> Option<Arc<SkinnedAsset>> {
    load_project_asset(assets?, content).ok()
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
    let scale = mesh_pose::scale_of(&asset, size.to_glam());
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
    model: MeshSource,
) -> Option<SkinnedDraw> {
    let (asset, palette) = if model.asset.rigid {
        let asset = model.asset;
        let cf = dm.property(id, n::CFrame)?.as_cframe()?;
        let size = dm.property(id, n::Size)?.as_vector3()?.to_glam();
        let matrix =
            Mat4::from(cf.to_affine()) * Mat4::from_scale(mesh_pose::scale_of(&asset, size));
        (asset, crate::skinned::DrawTransform::Rigid(matrix))
    } else {
        let pose = mesh_pose::pose_model(dm, id, model)?;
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

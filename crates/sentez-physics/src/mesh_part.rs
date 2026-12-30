//! Convex collision geometry for rigid local assets. The host owns asset resolution.

use crate::config::Config;
use rapier3d::math::Point;
use rapier3d::parry::transformation::vhacd::VHACDParameters;
use rapier3d::prelude::{MassProperties, SharedShape};
use sentez_dom::DataModel;
use sentez_types::spatial::CollisionMesh;
use sentez_types::{names as n, InstanceId, Vector3};
use std::collections::HashMap;

/// Returns part-local vertices scaled to the requested size, within the vertex budget.
pub type MeshSource =
    Box<dyn Fn(&str, Vector3, usize, usize) -> Option<CollisionMesh> + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct MeshKey {
    content: String,
    precise: bool,
}

pub(crate) fn hull_asset(dm: &DataModel, id: InstanceId, cfg: &Config) -> Option<MeshKey> {
    if dm.class(id)? != n::MeshPart {
        return None;
    }
    let fidelity = dm
        .property(id, n::CollisionFidelity)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info(n::CollisionFidelity)?.by_value(v));
    if fidelity.is_some_and(|f| f.name == cfg.mesh_box_fidelity) {
        return None;
    }
    let content = dm.property(id, n::MeshId)?;
    let key = content.as_str()?;
    (!key.is_empty()).then(|| MeshKey {
        content: key.to_owned(),
        precise: fidelity.is_some_and(|f| f.name == cfg.mesh_precise_fidelity),
    })
}

type HullKey = (MeshKey, u32, u32, u32);

fn decompose(points: &[Point<f32>], indices: &[u32], cfg: &Config) -> Option<Hull> {
    use rapier3d::math::DIM;
    if indices.is_empty()
        || !indices.len().is_multiple_of(DIM)
        || indices.len() / DIM > cfg.mesh_triangle_budget
        || indices.iter().any(|&i| i as usize >= points.len())
    {
        return None;
    }
    let triangles: Vec<[u32; DIM]> = indices
        .chunks_exact(DIM)
        .map(|t| [t[0], t[1], t[2]])
        .collect();
    let params = VHACDParameters {
        resolution: cfg.mesh_decomposition_resolution,
        max_convex_hulls: cfg.mesh_decomposition_parts,
        ..Default::default()
    };
    std::panic::catch_unwind(|| {
        SharedShape::convex_decomposition_with_params(points, &triangles, &params)
    })
    .ok()
    .and_then(Hull::new)
}

#[derive(Clone)]
pub(crate) struct Hull {
    pub shape: SharedShape,
    pub unit: MassProperties,
}

impl Hull {
    fn new(shape: SharedShape) -> Option<Self> {
        let unit = shape.mass_properties(1.);
        let volume = unit.mass();
        (volume.is_finite()
            && volume > 0.
            && unit.local_com.iter().all(|x| x.is_finite())
            && unit
                .principal_inertia()
                .iter()
                .all(|x| x.is_finite() && *x > 0.))
        .then_some(Self { shape, unit })
    }
}

struct Entry {
    used: u64,
    hull: Option<Hull>,
}

#[derive(Default)]
pub(crate) struct Hulls {
    source: Option<MeshSource>,
    cache: HashMap<HullKey, Entry>,
    clock: u64,
}

impl Hulls {
    pub(crate) fn install(&mut self, source: MeshSource) {
        self.source = Some(source);
        self.cache.clear();
    }

    pub(crate) fn shape(&mut self, asset: &MeshKey, size: Vector3, cfg: &Config) -> Option<Hull> {
        let source = self.source.as_ref()?;
        let key = (
            asset.to_owned(),
            size.x.to_bits(),
            size.y.to_bits(),
            size.z.to_bits(),
        );
        self.clock = self.clock.wrapping_add(1);
        if let Some(entry) = self.cache.get_mut(&key) {
            entry.used = self.clock;
            return entry.hull.clone();
        }
        let index_limit = if asset.precise {
            cfg.mesh_triangle_budget.saturating_mul(rapier3d::math::DIM)
        } else {
            0
        };
        let hull =
            source(&asset.content, size, cfg.mesh_hull_vertices, index_limit).and_then(|mesh| {
                let CollisionMesh { vertices, indices } = mesh;
                if vertices.len() > cfg.mesh_hull_vertices
                    || vertices.iter().any(|v| !v.to_glam().is_finite())
                {
                    return None;
                }
                let points: Vec<_> = vertices
                    .into_iter()
                    .map(|v| Point::new(v.x, v.y, v.z))
                    .collect();
                if asset.precise {
                    if let Some(shape) = decompose(&points, &indices, cfg) {
                        return Some(shape);
                    }
                }
                let (vertices, indices) =
                    rapier3d::parry::transformation::try_convex_hull(&points).ok()?;
                SharedShape::convex_mesh(vertices, &indices).and_then(Hull::new)
            });
        if cfg.mesh_cache_entries == 0 {
            return hull;
        }
        if self.cache.len() >= cfg.mesh_cache_entries {
            if let Some(oldest) = self
                .cache
                .iter()
                .min_by_key(|(_, e)| e.used)
                .map(|(k, _)| k.clone())
            {
                self.cache.remove(&oldest);
            }
        }
        self.cache.insert(
            key,
            Entry {
                used: self.clock,
                hull: hull.clone(),
            },
        );
        hull
    }
}

#[cfg(test)]
mod tests;

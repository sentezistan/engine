//! Convex collision geometry for rigid local assets. The host owns asset resolution.

use crate::config::Config;
use rapier3d::math::Point;
use rapier3d::prelude::SharedShape;
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId, Vector3};
use std::collections::HashMap;

/// Returns part-local vertices scaled to the requested size, within the vertex budget.
pub type MeshSource = Box<dyn Fn(&str, Vector3, usize) -> Option<Vec<Vector3>> + Send + Sync>;

pub(crate) fn hull_asset(dm: &DataModel, id: InstanceId, cfg: &Config) -> Option<String> {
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
    (!key.is_empty()).then(|| key.to_owned())
}

type HullKey = (String, u32, u32, u32);

#[derive(Default)]
pub(crate) struct Hulls {
    source: Option<MeshSource>,
    cache: HashMap<HullKey, Option<SharedShape>>,
}

impl Hulls {
    pub(crate) fn install(&mut self, source: MeshSource) {
        self.source = Some(source);
        self.cache.clear();
    }

    pub(crate) fn shape(
        &mut self,
        asset: &str,
        size: Vector3,
        cfg: &Config,
    ) -> Option<SharedShape> {
        let source = self.source.as_ref()?;
        let key = (
            asset.to_owned(),
            size.x.to_bits(),
            size.y.to_bits(),
            size.z.to_bits(),
        );
        if let Some(result) = self.cache.get(&key) {
            return result.clone();
        }
        let hull = source(asset, size, cfg.mesh_hull_vertices).and_then(|vertices| {
            if vertices.len() > cfg.mesh_hull_vertices
                || vertices.iter().any(|v| !v.to_glam().is_finite())
            {
                return None;
            }
            let points: Vec<_> = vertices
                .into_iter()
                .map(|v| Point::new(v.x, v.y, v.z))
                .collect();
            let (vertices, indices) =
                rapier3d::parry::transformation::try_convex_hull(&points).ok()?;
            SharedShape::convex_mesh(vertices, &indices).filter(|shape| {
                let volume = shape.mass_properties(1.).mass();
                volume.is_finite() && volume > 0.
            })
        });
        if self.cache.len() >= cfg.mesh_cache_entries {
            self.cache.clear();
        }
        self.cache.insert(key, hull.clone());
        hull
    }
}

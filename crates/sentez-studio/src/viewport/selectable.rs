//! What the mouse can select in the 3D view: unlocked parts, grouped by their top Model.

use super::outline::Bounds;
use sentez_dom::DataModel;
use sentez_render::camera::Ray;
use sentez_types::{names, CFrame, InstanceId, Variant, Vector3};

pub(super) struct Part {
    pub id: InstanceId,
    pub cframe: CFrame,
    pub size: Vector3,
}

impl Part {
    pub fn bounds(&self) -> Bounds {
        Bounds::new(&self.cframe, self.size)
    }
}

type Draw = sentez_render::skinned::SkinnedDraw;
pub(super) fn index(skins: &[Draw]) -> std::collections::HashMap<InstanceId, Vec<&Draw>> {
    let mut map = std::collections::HashMap::new();
    for draw in skins {
        map.entry(draw.id).or_insert_with(Vec::new).push(draw);
    }
    map
}
#[cfg(test)]
pub(super) fn visible_bounds(part: &Part, skins: &[Draw]) -> Bounds {
    indexed_bounds(part, index(skins).get(&part.id).map_or(&[], Vec::as_slice))
}
/// The box of what is on screen: a skinned part follows its pose, not its `CFrame`.
pub(super) fn indexed_bounds(part: &Part, skins: &[&Draw]) -> Bounds {
    let posed: Vec<_> = skins
        .iter()
        .filter(|d| d.id == part.id)
        .map(|d| {
            let (lo, hi) = d.asset.bounds(&d.palette);
            let center = Vector3::from_glam((lo + hi) / 2.);
            Bounds::new(&CFrame::from_position(center), Vector3::from_glam(hi - lo))
        })
        .collect();
    if posed.is_empty() {
        part.bounds()
    } else {
        Bounds::union(&posed)
    }
}

pub(super) fn locked(dm: &DataModel, id: InstanceId) -> bool {
    matches!(dm.property(id, names::Locked), Some(Variant::Bool(true)))
}

/// Every unlocked part under Workspace, fully transparent ones included.
pub(super) fn parts(dm: &DataModel) -> Vec<Part> {
    let Some(ws) = dm.find_service(names::Workspace) else {
        return Vec::new();
    };
    dm.descendants(ws)
        .into_iter()
        .filter(|&id| dm.is_a(id, names::BasePart) && !dm.is_a(id, names::Terrain))
        .filter(|&id| !locked(dm, id))
        .filter_map(|id| {
            Some(Part {
                id,
                cframe: dm.property(id, names::CFrame)?.as_cframe()?,
                size: match dm.property(id, names::Size)? {
                    Variant::Vector3(v) => v,
                    _ => return None,
                },
            })
        })
        .collect()
}

/// The outermost Model below Workspace holding `part`, or the part itself.
pub(super) fn owner(dm: &DataModel, part: InstanceId) -> InstanceId {
    let workspace = dm.find_service(names::Workspace);
    let mut owner = part;
    let mut cursor = dm.parent(part);
    while let Some(id) = cursor.filter(|&id| Some(id) != workspace) {
        if dm.is_a(id, names::Model) && !dm.is_a(id, names::Workspace) {
            owner = id;
        }
        cursor = dm.parent(id);
    }
    owner
}

/// Nearest unlocked part hit by `ray`, with its distance.
pub(super) fn pick(
    dm: &DataModel,
    skins: &[sentez_render::skinned::SkinnedDraw],
    ray: Ray,
) -> Option<(InstanceId, f32)> {
    let groups = index(skins);
    parts(dm)
        .iter()
        .filter_map(|p| {
            // A mesh may be drawn in several pieces; the nearest one counts.
            let t = if let Some(draws) = groups.get(&p.id) {
                draws
                    .iter()
                    .filter_map(|d| sentez_render::pick::hit_skin(d, ray))
                    .min_by(f32::total_cmp)?
            } else {
                sentez_render::pick::hit(&p.cframe, p.size, ray)?
            };
            Some((p.id, t))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

//! Prompt candidates and visibility checks shared by keyboard and held input.
use super::*;
use sentez_dom::DataModel;
use sentez_types::Variant;

#[derive(Default)]
pub(super) struct Candidates {
    revision: Option<u64>,
    ids: Vec<InstanceId>,
}

impl Candidates {
    pub fn matching(&mut self, dm: &DataModel, key: i32) -> Vec<InstanceId> {
        let Some(ws) = dm.find_service(n::Workspace) else {
            return Vec::new();
        };
        if !self
            .revision
            .is_some_and(|rev| dm.structure_preserved_since(rev, |_| false))
        {
            self.ids = dm.descendants(ws);
            self.ids
                .retain(|&id| dm.class(id) == Some(n::ProximityPrompt));
            self.ids.shrink_to_fit();
        }
        self.revision = Some(dm.revision());
        self.ids
            .iter()
            .copied()
            .filter(|&id| {
                dm.property(id, n::KeyboardKeyCode)
                    .and_then(|v| v.as_enum_value())
                    == Some(key)
            })
            .collect()
    }
}

fn location(dm: &DataModel, id: InstanceId) -> Option<(InstanceId, V)> {
    let parent = dm.parent(id)?;
    if dm.is_a(parent, n::Attachment) {
        let pos = dm.property(parent, n::WorldPosition)?.as_vector3()?;
        Some((dm.parent(parent)?, pos))
    } else if dm.is_a(parent, n::BasePart) {
        Some((parent, dm.property(parent, n::Position)?.as_vector3()?))
    } else if dm.is_a(parent, n::Model) {
        Some((
            parent,
            crate::api::pv_instance::pivot_of(dm, parent).position,
        ))
    } else {
        None
    }
}

pub(super) struct Viewer {
    pub character: InstanceId,
    pub position: V,
    pub cutoff: f64,
}

impl Viewer {
    pub fn distance(&self, shared: &Shared, id: InstanceId) -> Option<f32> {
        let mut dm = shared.dm.borrow_mut();
        let ws = dm.find_service(n::Workspace)?;
        if !dm.is_descendant_of(id, ws) || !dm.property(id, n::Enabled)?.as_bool()? {
            return None;
        }
        let (holder, pos) = location(&dm, id)?;
        let distance = (pos - self.position).magnitude();
        if distance > dm.property(id, n::MaxActivationDistance)?.as_f64()? as f32 {
            return None;
        }
        if !dm.property(id, n::RequiresLineOfSight)?.as_bool()? {
            return Some(distance);
        }
        let Variant::Ref(Some(camera)) = dm.property(ws, n::CurrentCamera)? else {
            return None;
        };
        let origin = dm.property(camera, n::CFrame)?.as_cframe()?.position;
        let mut physics = shared.physics.borrow_mut();
        let mut query = sentez_physics::default_params(&physics);
        for root in [self.character, holder] {
            query.filter.insert(root);
            query.filter.extend(dm.descendants(root));
        }
        while let Some(hit) = physics.raycast(&mut dm, origin, pos - origin, &query) {
            let transparency = dm
                .property(hit.part, n::Transparency)
                .and_then(|v| v.as_f64())
                .unwrap_or_default();
            if transparency <= self.cutoff || !query.filter.insert(hit.part) {
                return None;
            }
        }
        Some(distance)
    }
}

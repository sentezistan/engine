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
    pub fn ids(&mut self, dm: &DataModel) -> &[InstanceId] {
        if self.revision != Some(dm.hierarchy_revision()) {
            self.ids.clear();
            if let Some(ws) = dm.find_service(n::Workspace) {
                self.ids.extend(
                    dm.descendants(ws)
                        .into_iter()
                        .filter(|&id| dm.class(id) == Some(n::ProximityPrompt)),
                );
            }
            self.revision = Some(dm.hierarchy_revision());
        }
        &self.ids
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
    fn visible(
        &self,
        shared: &Shared,
        id: InstanceId,
        lens: &crate::api::camera::Lens,
    ) -> Option<(V, f32)> {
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
        let (screen, visible) = crate::api::camera::project(lens, pos);
        if !visible {
            return None;
        }
        let origin = lens.cframe.position;
        let rank = lens.cframe.look_vector().dot((pos - origin).unit());
        if !dm.property(id, n::RequiresLineOfSight)?.as_bool()? {
            return Some((screen, rank));
        }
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
        Some((screen, rank))
    }

    pub fn select(&self, shared: &Shared, ids: &[InstanceId], gamepad: bool) -> Vec<PromptView> {
        let lens = {
            let dm = shared.dm.borrow();
            let camera = dm
                .find_service(n::Workspace)
                .and_then(|ws| dm.property(ws, n::CurrentCamera));
            let Some(Variant::Ref(Some(camera))) = camera else {
                return Vec::new();
            };
            crate::api::camera::from_camera(&dm, camera)
        };
        let mut ranked = Vec::new();
        for &id in ids {
            let Some((screen, rank)) = self.visible(shared, id, &lens) else {
                continue;
            };
            let dm = shared.dm.borrow();
            let property = if gamepad {
                n::GamepadKeyCode
            } else {
                n::KeyboardKeyCode
            };
            let Some(Variant::Enum(key)) = dm.property(id, property) else {
                continue;
            };
            let Some(label) = dm
                .db()
                .enum_info(&key.enum_name)
                .and_then(|info| info.by_value(key.value))
            else {
                continue;
            };
            let mode = enum_label(&dm, id, n::Exclusivity);
            let group = match mode {
                Some("AlwaysShow") => None,
                Some("OneGlobally") => Some(None),
                _ => Some(Some(key.value)),
            };
            let offset = match dm.property(id, n::UIOffset) {
                Some(Variant::Vector2(v)) => v,
                _ => Vector2::ZERO,
            };
            let view = PromptView {
                id,
                key: key.value,
                label: label.name.clone(),
                point: Vector2::new(screen.x + offset.x, screen.y + offset.y),
                custom: enum_label(&dm, id, n::Style) == Some("Custom"),
                progress: 0.,
            };
            ranked.push((rank, group, view));
        }
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
        let mut selected = std::collections::HashSet::new();
        ranked
            .into_iter()
            .filter_map(|(_, group, view)| {
                if group.is_some_and(|key| !selected.insert(key)) {
                    None
                } else {
                    Some(view)
                }
            })
            .collect()
    }
}

fn enum_label<'a>(dm: &'a DataModel, id: InstanceId, property: &str) -> Option<&'a str> {
    let Variant::Enum(item) = dm.property(id, property)? else {
        return None;
    };
    Some(
        dm.db()
            .enum_info(&item.enum_name)?
            .by_value(item.value)?
            .name
            .as_str(),
    )
}

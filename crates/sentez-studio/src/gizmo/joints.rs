//! Editor markers and local-space editing of attachment hierarchies.
use super::View;
use crate::{config, session::EditorSession, ui::rgb};
use sentez_dom::DataModel;
use sentez_types::{names as n, CFrame, InstanceId, Variant};

fn local(dm: &DataModel, id: InstanceId) -> Option<CFrame> {
    let cf = dm.property(id, n::CFrame)?.as_cframe()?;
    if dm.is_a(id, n::Bone) {
        Some(cf.mul_cframe(dm.property(id, n::Transform)?.as_cframe()?))
    } else {
        Some(cf)
    }
}

pub(super) fn world(dm: &DataModel, id: InstanceId) -> Option<CFrame> {
    let mut at = id;
    let mut cf = CFrame::IDENTITY;
    while dm.is_a(at, n::Attachment) {
        cf = local(dm, at)?.mul_cframe(cf);
        at = dm.parent(at)?;
    }
    if !dm.is_a(at, n::BasePart) {
        return None;
    }
    Some(local(dm, at)?.mul_cframe(cf))
}

pub(super) fn write(dm: &mut DataModel, id: InstanceId, target: CFrame) {
    let Some(parent) = dm.parent(id).and_then(|p| world(dm, p)) else {
        return;
    };
    let mut cf = parent.inverse().mul_cframe(target);
    if dm.is_a(id, n::Bone) {
        if let Some(delta) = dm.property(id, n::Transform).and_then(|v| v.as_cframe()) {
            cf = cf.mul_cframe(delta.inverse());
        }
    }
    let _ = dm.set_property(id, n::CFrame, Variant::CFrame(cf));
}

#[derive(Default)]
pub struct Markers {
    revision: Option<u64>,
    ids: Vec<InstanceId>,
}

impl Markers {
    /// Draws every attachment and bone in the Workspace; returns the one under the pointer.
    pub fn paint(
        &mut self,
        painter: &egui::Painter,
        view: &View,
        s: &EditorSession,
        pointer: Option<egui::Pos2>,
    ) -> Option<InstanceId> {
        let dm = s.dm.borrow();
        if self.revision != Some(dm.revision()) {
            if self
                .revision
                .and_then(|r| dm.property_changes_since(r))
                .is_none()
            {
                self.ids.clear();
                if let Some(ws) = dm.find_service(n::Workspace) {
                    self.ids.extend(
                        dm.descendants(ws)
                            .into_iter()
                            .filter(|&id| dm.is_a(id, n::Attachment)),
                    );
                }
            }
            self.revision = Some(dm.revision());
        }
        let g = config::gizmo();
        let project = |id| view.project(world(&dm, id)?.position.to_glam());
        let mut hit = None;
        let mut distance = g.pivot.ring_radius;
        for &id in &self.ids {
            let Some(p) = project(id) else { continue };
            let bone = dm.is_a(id, n::Bone);
            let color = rgb(if bone {
                g.colors.pivot_ring
            } else {
                g.colors.axis_y
            });
            if bone {
                let parent = dm.parent(id).filter(|&parent| dm.is_a(parent, n::Bone));
                if let Some(q) = parent.and_then(project) {
                    painter.line_segment([q, p], egui::Stroke::new(g.move_tool.line_width, color));
                }
            }
            painter.circle_filled(p, g.pivot.dot_radius, color);
            if s.selection.contains(&id) {
                painter.circle_stroke(
                    p,
                    g.pivot.ring_radius,
                    egui::Stroke::new(g.move_tool.line_width, rgb(g.colors.pivot_dot)),
                );
            }
            if let Some(d) = pointer.map(|at| at.distance(p)).filter(|&d| d <= distance) {
                hit = Some(id);
                distance = d;
            }
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::Vector3;

    #[test]
    fn editing_nested_joint_preserves_parent_and_pose() {
        let s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let part = dm.create(n::Part).unwrap();
        let bone = dm.create(n::Bone).unwrap();
        let point = dm.create(n::Attachment).unwrap();
        dm.set_parent(bone, Some(part)).unwrap();
        dm.set_parent(point, Some(bone)).unwrap();
        let offset = CFrame::from_position(Vector3::new(2., 0., 0.));
        dm.set_property(bone, n::Transform, Variant::CFrame(offset))
            .unwrap();
        write(&mut dm, bone, offset);
        write(&mut dm, point, CFrame::IDENTITY);
        assert_eq!(world(&dm, bone), Some(offset));
        assert_eq!(world(&dm, point), Some(CFrame::IDENTITY));
        assert_eq!(dm.property(bone, n::Transform), Some(Variant::CFrame(offset)));
    }
}

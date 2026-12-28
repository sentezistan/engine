use super::drag::{Start, Update};
use super::frame::PartXf;
use super::settings::Tool;
use crate::session::EditorSession;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};
use std::collections::HashSet;

pub(crate) fn part_transform(dm: &sentez_dom::DataModel, id: InstanceId) -> Option<PartXf> {
    let cf = dm.property(id, sentez_types::names::CFrame)?.as_cframe()?;
    let size = dm.property(id, sentez_types::names::Size)?.as_vector3()?;
    Some(PartXf {
        position: cf.position.to_glam(),
        rotation: cf.rotation,
        size: size.to_glam(),
    })
}

/// Selected parts, including the parts inside selected models, with their current transforms.
pub fn selected_starts(s: &EditorSession) -> Vec<Start> {
    let dm = s.dm.borrow();
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    let mut poses = super::joints::Poses::default();
    let assets = s.path.as_deref().map(sentez_project::pack::assets_beside);
    for root in dm.selection_roots(&s.selection) {
        if dm.is_a(root, sentez_types::names::Attachment) {
            if let Some(cf) = poses.resolve(&dm, root, assets.as_deref()) {
                if seen.insert(root) {
                    let xf = PartXf {
                        position: cf.position.to_glam(),
                        rotation: cf.rotation,
                        size: Vec3::ZERO,
                    };
                    out.push(Start { id: root, xf });
                }
            }
            continue;
        }
        let mut ids = vec![root];
        ids.extend(dm.descendants(root));
        for id in ids {
            if !dm.is_a(id, sentez_types::names::BasePart) || !seen.insert(id) {
                continue;
            }
            if let Some(xf) = part_transform(&dm, id) {
                out.push(Start { id, xf });
            }
        }
    }
    out
}

/// Moves the stored pivot of every model that is dragged whole by the same rigid step as its
/// parts. Call before the parts are written: the step is measured from where they are now.
fn carry_pivots(dm: &mut sentez_dom::DataModel, selection: &[InstanceId], updates: &[Update]) {
    let mut seen = HashSet::new();
    for &root in selection {
        let mut ids = vec![root];
        ids.extend(dm.descendants(root));
        for id in ids {
            if !dm.is_a(id, sentez_types::names::Model) || !seen.insert(id) {
                continue;
            }
            let assigned = dm
                .instance(id)
                .is_some_and(|i| i.props.contains_key(sentez_types::names::WorldPivot));
            let Some(mut pivot) = dm
                .property(id, sentez_types::names::WorldPivot)
                .and_then(|v| v.as_cframe())
                .filter(|_| assigned)
            else {
                continue;
            };
            let Some(u) = updates.iter().find(|u| dm.is_descendant_of(u.id, id)) else {
                continue;
            };
            let Some(old) = part_transform(dm, u.id) else {
                continue;
            };
            let step = u.rotation * old.rotation.transpose();
            let offset = pivot.position.to_glam() - old.position;
            pivot.position = Vector3::from_glam(u.position + step * offset);
            pivot.rotation = step * pivot.rotation;
            let _ = dm.set_property(id, sentez_types::names::WorldPivot, Variant::CFrame(pivot));
        }
    }
}

/// Writes drag results; consecutive writes of one drag merge into a single undo step.
pub fn write_updates(s: &mut EditorSession, tool: Tool, drag_key: u64, updates: &[Update]) {
    let key = format!("gizmo.{drag_key}");
    s.begin_gesture(&key);
    let resize = tool == Tool::Scale;
    let selection = s.selection.clone();
    let mut poses = super::joints::Poses::default();
    let assets = s.path.as_deref().map(sentez_project::pack::assets_beside);
    s.edit(tool.undo_label(), Some(key), |dm| {
        if !resize {
            carry_pivots(dm, &selection, updates);
        }
        for u in updates {
            let cf = CFrame {
                position: Vector3::from_glam(u.position),
                rotation: u.rotation,
            };
            if dm.is_a(u.id, sentez_types::names::Attachment) {
                // `cf` is in world space; attachments store it relative to their parent.
                if !resize {
                    super::joints::write(dm, u.id, cf, &mut poses, assets.as_deref());
                }
                continue;
            }
            let _ = dm.set_property(u.id, sentez_types::names::CFrame, Variant::CFrame(cf));
            if resize {
                let _ = dm.set_property(
                    u.id,
                    sentez_types::names::Size,
                    Variant::Vector3(Vector3::from_glam(u.size.max(Vec3::splat(0.0)))),
                );
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::{glam::Mat3, names};

    fn pivot(s: &EditorSession, model: InstanceId) -> CFrame {
        let dm = s.dm.borrow();
        dm.property(model, names::WorldPivot)
            .and_then(|v| v.as_cframe())
            .unwrap()
    }

    #[test]
    fn a_dragged_model_takes_its_stored_pivot_along() {
        let mut s = EditorSession::new();
        s.insert(names::Model);
        let model = s.primary().unwrap();
        s.insert(names::Part);
        let part = s.primary().unwrap();
        s.edit("setup", None, |dm| {
            dm.set_parent(part, Some(model)).unwrap();
            let at = |x, y| Variant::CFrame(CFrame::from_position(Vector3::new(x, y, 0.)));
            dm.set_property(part, names::CFrame, at(2., 0.)).unwrap();
            dm.set_property(model, names::WorldPivot, at(2., 3.))
                .unwrap();
        });
        let turn = Mat3::from_rotation_z(std::f32::consts::FRAC_PI_2);
        let drag = |s: &mut EditorSession, tool, position: Vec3, rotation: Mat3| {
            let size = part_transform(&s.dm.borrow(), part).unwrap().size;
            let update = Update {
                id: part,
                position,
                rotation,
                size,
            };
            write_updates(s, tool, 1, &[update]);
        };

        // Moving one part of a model leaves the model's pivot where it is.
        s.selection = vec![part];
        drag(&mut s, Tool::Move, Vec3::new(4., 0., 0.), Mat3::IDENTITY);
        assert_eq!(pivot(&s, model).position, Vector3::new(2., 3., 0.));

        // Every frame of a drag writes again; the pivot must not run ahead of the parts.
        s.selection = vec![model];
        drag(&mut s, Tool::Move, Vec3::new(9., 0., 0.), Mat3::IDENTITY);
        drag(&mut s, Tool::Move, Vec3::new(9., 0., 0.), Mat3::IDENTITY);
        assert_eq!(pivot(&s, model).position, Vector3::new(7., 3., 0.));

        drag(&mut s, Tool::Rotate, Vec3::new(9., 0., 0.), turn);
        let turned = pivot(&s, model);
        assert!((turned.position.to_glam() - Vec3::new(6., -2., 0.)).length() < 1e-4);
        assert!(turned.rotation.abs_diff_eq(turn, 1e-4));
    }
}

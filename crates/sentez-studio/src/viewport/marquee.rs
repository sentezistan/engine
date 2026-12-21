use super::outline::Bounds;
use crate::{config, gizmo::View, session::EditorSession};
use egui::{PointerButton, Pos2, Rect, Response};
use sentez_render::{pick::pick, DrawPart, Scene};
use sentez_types::{names, InstanceId, Variant};

struct Drag {
    origin: Pos2,
    toggle: bool,
    epoch: u64,
}

#[derive(Default)]
pub(super) struct Marquee {
    pending: Option<Drag>,
    pub preview: Option<(Rect, Vec<InstanceId>)>,
}

fn covered(part: &DrawPart, view: &View, area: Rect, intersect: bool) -> bool {
    let corners = Bounds::part(part).corners(view);
    if !intersect {
        return corners.iter().all(|p| p.is_some_and(|v| area.contains(v)));
    }
    let mut bounds = Rect::NOTHING;
    for p in corners.into_iter().flatten() {
        bounds.extend_with(p);
    }
    area.intersects(bounds)
}

fn selection(
    s: &EditorSession,
    scene: &Scene,
    view: &View,
    area: Rect,
    toggle: bool,
) -> Vec<InstanceId> {
    let dm = s.dm.borrow();
    let mut hits = Vec::new();
    for p in scene.cpu_parts() {
        if s.explorer_matches
            .as_ref()
            .is_some_and(|set| !set.contains(&p.id))
            || matches!(dm.property(p.id, names::Locked), Some(Variant::Bool(true)))
            || !covered(p, view, area, config::explorer().marquee.intersect)
        {
            continue;
        }
        hits.push(p.id);
    }
    if !toggle {
        return hits;
    }
    let mut added = hits
        .iter()
        .copied()
        .collect::<std::collections::HashSet<_>>();
    let mut ids = s.selection.clone();
    ids.retain(|id| !added.remove(id));
    ids.extend(hits.into_iter().filter(|id| added.contains(id)));
    ids
}

impl Marquee {
    pub fn update(
        &mut self,
        resp: &Response,
        s: &mut EditorSession,
        view: &View,
        scene: &Scene,
        enabled: bool,
    ) {
        self.preview = None;
        let primary = PointerButton::Primary;
        let (cancel, pressed, down, released, pos, modifiers) = resp.ctx.input(|i| {
            let p = &i.pointer;
            (
                !i.focused
                    || p.secondary_down()
                    || p.middle_down()
                    || i.key_pressed(egui::Key::Escape),
                p.button_pressed(primary),
                p.primary_down(),
                p.button_released(primary),
                p.interact_pos(),
                i.modifiers,
            )
        });
        if !enabled || s.is_playing() || cancel || (!down && !released) {
            self.pending = None;
            return;
        }
        if pressed {
            self.pending = resp
                .ctx
                .input(|i| i.pointer.press_origin())
                .filter(|p| {
                    resp.is_pointer_button_down_on()
                        && view.rect.contains(*p)
                        && pick(scene, view.ray(*p)).is_none()
                        && !super::transform_tool::on_handle(s, view, *p)
                })
                .map(|origin| Drag {
                    origin,
                    toggle: modifiers.shift || modifiers.command || modifiers.ctrl,
                    epoch: s.documents.epoch,
                });
        }
        let Some(drag) = self.pending.as_ref() else {
            return;
        };
        if drag.epoch != s.documents.epoch
            || !(resp.dragged_by(primary) || resp.drag_stopped_by(primary))
        {
            if released {
                self.pending = None;
            }
            return;
        }
        let Some(end) = pos else {
            self.pending = None;
            return;
        };
        let area = Rect::from_two_pos(drag.origin, view.rect.clamp(end));
        let ids = selection(s, scene, view, area, drag.toggle);
        if released {
            self.pending = None;
            s.commit_box(ids);
        } else {
            self.preview = Some((area, ids));
        }
    }

    pub fn paint(&self, painter: &egui::Painter) {
        if let Some((rect, _)) = &self.preview {
            let style = &config::explorer().marquee;
            let (r, g, b) = style.color;
            painter.rect(
                *rect,
                0.,
                egui::Color32::from_rgba_unmultiplied(r, g, b, style.opacity),
                egui::Stroke::new(style.stroke, egui::Color32::from_rgb(r, g, b)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_render::camera::Camera;
    use sentez_types::glam::Vec3;
    fn fixture() -> (EditorSession, Scene, Camera) {
        let s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let ws = dm.find_service(names::Workspace).unwrap();
        let id = dm.create(names::Part).unwrap();
        dm.set_parent(id, Some(ws)).unwrap();
        let mut scene = sentez_render::scene::extract(&dm);
        scene.parts.retain(|p| p.id == id);
        drop(dm);
        (
            s,
            scene,
            Camera {
                eye: Vec3::Z * 10.,
                yaw: 0.,
                pitch: 0.,
                fov_degrees: 90.,
            },
        )
    }
    #[test]
    fn placed_mannequin_is_found_by_box_click_and_outline_as_the_mesh_object() {
        use crate::viewport::outline::Plan;
        let s = EditorSession::new();
        let (model, mesh) = {
            let mut dm = s.dm.borrow_mut();
            let ws = dm.find_service(names::Workspace).unwrap();
            let (model, _) =
                sentez_dom::character::mannequin(&mut dm, sentez_types::CFrame::IDENTITY).unwrap();
            dm.set_parent(model, Some(ws)).unwrap();
            let name = &sentez_dom::character::CONFIG.visual_name;
            (model, dm.find_first_child(model, name, false).unwrap())
        };
        let scene = sentez_render::scene::extract(&s.dm.borrow());
        let cam = Camera {
            eye: Vec3::Z * 30.,
            yaw: 0.,
            pitch: 0.,
            fov_degrees: 90.,
        };
        let view = View {
            camera: &cam,
            rect: Rect::from_min_size(egui::pos2(20., 50.), egui::vec2(400., 400.)),
        };
        let boxed = selection(&s, &scene, &view, view.rect, false);
        assert!(boxed.contains(&mesh));
        let root =
            s.dm.borrow()
                .find_first_child(model, &sentez_dom::character::CONFIG.root_name, false)
                .unwrap();
        assert!(!boxed.contains(&root));
        let ray = view.ray(view.rect.center());
        let mut only_mesh = scene.clone();
        only_mesh.parts.clear();
        assert_eq!(
            sentez_render::pick::pick(&only_mesh, ray).map(|h| h.0),
            Some(mesh)
        );
        let plan = Plan::new(&s.dm.borrow(), &scene, &[model]);
        assert_eq!(plan.boxes_len(), 1);
    }
    #[test]
    fn projected_inside_outside_partial_and_behind() {
        let (_, scene, cam) = fixture();
        let view = View {
            camera: &cam,
            rect: Rect::from_min_size(egui::pos2(20., 50.), egui::vec2(400., 400.)),
        };
        let p = &scene.parts[0];
        let partial = Rect::from_min_max(view.rect.min, view.rect.center());
        assert!(covered(p, &view, view.rect, false));
        assert!(!covered(
            p,
            &view,
            Rect::from_min_size(view.rect.min, egui::vec2(8., 8.)),
            true
        ));
        assert!(covered(p, &view, partial, true));
        assert!(!covered(p, &view, partial, false));
        let behind = Camera {
            yaw: std::f32::consts::PI,
            ..cam.clone()
        };
        assert!(!covered(
            p,
            &View {
                camera: &behind,
                ..view
            },
            view.rect,
            true
        ));
    }
    #[test]
    fn shift_toggle_locked_filtered_and_single_undo() {
        let (mut s, scene, cam) = fixture();
        let view = View {
            camera: &cam,
            rect: Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 400.)),
        };
        let id = scene.parts[0].id;
        let root = s.dm.borrow().root();
        s.selection = vec![root];
        let ids = selection(&s, &scene, &view, view.rect, true);
        assert_eq!(ids, vec![root, id]);
        s.commit_box(ids);
        assert_eq!(selection(&s, &scene, &view, view.rect, true), vec![root]);
        s.undo();
        assert_eq!(s.selection, vec![root]);
        assert!(!s.history.can_undo());
        s.redo();
        assert_eq!(s.selection, vec![root, id]);
        assert!(!s.dirty);
        s.explorer_matches = Some(Default::default());
        assert!(selection(&s, &scene, &view, view.rect, false).is_empty());
        s.explorer_matches = None;
        s.dm.borrow_mut()
            .set_property(id, names::Locked, Variant::Bool(true))
            .unwrap();
        assert!(selection(&s, &scene, &view, view.rect, false).is_empty());
    }
}

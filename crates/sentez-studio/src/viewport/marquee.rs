use super::{outline::Bounds, selectable};
use crate::{config, gizmo::View, session::EditorSession};
use egui::{PointerButton, Pos2, Rect, Response};
use sentez_types::InstanceId;
use std::collections::{HashMap, HashSet};

type Centers = Vec<(InstanceId, sentez_types::glam::Vec3)>;
struct Drag {
    centers: Centers,
    revision: Option<(u64, u64)>,
    origin: Pos2,
    toggle: bool,
    epoch: u64,
}

#[derive(Default)]
pub(super) struct Marquee {
    pending: Option<Drag>,
    pub preview: Option<(Rect, Vec<InstanceId>)>,
}

/// A selectable is boxed when the centre of its bounds is in front of the camera and
/// inside the rectangle, whatever covers it.
#[cfg(test)]
fn selection(
    s: &EditorSession,
    view: &View,
    area: Rect,
    toggle: bool,
    skins: &[sentez_render::skinned::SkinnedDraw],
) -> Vec<InstanceId> {
    selection_with_markers(
        s,
        view,
        area,
        toggle,
        &centers(s, skins),
        &Default::default(),
    )
}
fn centers(s: &EditorSession, skins: &[sentez_render::skinned::SkinnedDraw]) -> Centers {
    let dm = s.dm.borrow();
    let mut order = Vec::new();
    let mut groups: HashMap<InstanceId, Vec<Bounds>> = HashMap::new();
    let indexed = selectable::index(skins);
    for p in selectable::parts(&dm) {
        let owner = selectable::owner(&dm, p.id);
        let group = groups.entry(owner).or_insert_with(|| {
            order.push(owner);
            Vec::new()
        });
        group.push(selectable::indexed_bounds(
            &p,
            indexed.get(&p.id).map_or(&[], Vec::as_slice),
        ));
    }
    order
        .into_iter()
        .map(|id| (id, Bounds::union(&groups[&id]).center))
        .collect()
}
fn selection_with_markers(
    s: &EditorSession,
    view: &View,
    area: Rect,
    toggle: bool,
    centers: &[(InstanceId, sentez_types::glam::Vec3)],
    markers: &crate::gizmo::joints::Markers,
) -> Vec<InstanceId> {
    let hits: Vec<_> = centers
        .iter()
        .copied()
        .chain(markers.centers())
        .filter(|(id, pos)| {
            s.explorer_matches
                .as_ref()
                .is_none_or(|set| set.contains(id))
                && view.project(*pos).is_some_and(|p| area.contains(p))
        })
        .map(|(id, _)| id)
        .collect();
    if !toggle {
        return hits;
    }
    let mut added: HashSet<_> = hits.iter().copied().collect();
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
        enabled: bool,
        skins: &[sentez_render::skinned::SkinnedDraw],
        markers: &crate::gizmo::joints::Markers,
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
                        && selectable::pick(&s.dm.borrow(), skins, view.ray(*p)).is_none()
                        && !super::transform_tool::on_handle(s, view, *p)
                })
                .map(|origin| Drag {
                    centers: Vec::new(),
                    revision: None,
                    origin,
                    toggle: modifiers.shift || modifiers.command || modifiers.ctrl,
                    epoch: s.documents.epoch,
                });
        }
        let Some(drag) = self.pending.as_mut() else {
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
        if (end - drag.origin).length() <= config::explorer().marquee.min_drag {
            if released {
                if !drag.toggle && !resp.clicked_by(primary) {
                    s.commit_box(Vec::new());
                }
                self.pending = None;
            }
            return;
        }
        let revision = (s.dm.borrow().revision(), markers.scene_key());
        if drag.revision != Some(revision) {
            drag.centers = centers(s, skins);
            drag.revision = Some(revision);
        }
        let ids = selection_with_markers(s, view, area, drag.toggle, &drag.centers, markers);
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
            painter.rect_filled(
                *rect,
                0.,
                egui::Color32::from_rgba_unmultiplied(r, g, b, style.opacity),
            );
            painter.rect_stroke(
                rect.shrink(style.stroke / 2.0),
                0.,
                egui::Stroke::new(style.stroke, egui::Color32::from_rgb(r, g, b)),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_render::camera::Camera;
    use sentez_types::{glam::Vec3, names, CFrame, Variant, Vector3};
    #[test]
    fn selection_overlay_style() {
        let style = &config::explorer().marquee;
        assert_eq!(style.color, (90, 170, 255));
        assert_eq!(style.opacity, 30);
        assert_eq!(style.stroke, 1.);
    }

    fn fixture() -> (EditorSession, InstanceId, Camera) {
        let s = EditorSession::new();
        let id = {
            let mut dm = s.dm.borrow_mut();
            let ws = dm.find_service(names::Workspace).unwrap();
            for old in dm.descendants(ws) {
                if dm.is_a(old, names::BasePart) {
                    dm.destroy(old);
                }
            }
            let id = dm.create(names::Part).unwrap();
            dm.set_parent(id, Some(ws)).unwrap();
            id
        };
        (
            s,
            id,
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
        assert!(selection(&s, &view, view.rect, false, &[]).contains(&model));
        assert_eq!(selectable::owner(&s.dm.borrow(), mesh), model);
        let ray = view.ray(view.rect.center());
        let mut only_mesh = scene.clone();
        only_mesh.parts.clear();
        assert_eq!(
            sentez_render::pick::pick(&only_mesh, ray).map(|h| h.0),
            Some(mesh)
        );
        let plan = Plan::new(&s.dm.borrow(), &[model]);
        assert_eq!(plan.boxes_len(), 1);
    }
    fn square(camera: &Camera) -> View<'_> {
        View {
            camera,
            rect: Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 400.)),
        }
    }

    fn add(
        s: &EditorSession,
        parent: Option<InstanceId>,
        class: &str,
        x: f32,
        z: f32,
    ) -> InstanceId {
        let mut dm = s.dm.borrow_mut();
        let ws = dm.find_service(names::Workspace).unwrap();
        let id = dm.create(class).unwrap();
        dm.set_parent(id, parent.or(Some(ws))).unwrap();
        if class == names::Part {
            let cf = CFrame {
                position: Vector3::new(x, 0., z),
                ..CFrame::IDENTITY
            };
            dm.set_property(id, names::CFrame, Variant::CFrame(cf))
                .unwrap();
        }
        id
    }

    #[test]
    fn box_takes_centres_in_front_even_when_hidden_or_invisible() {
        let (s, front, cam) = fixture();
        let hidden = add(&s, None, names::Part, 0., -20.);
        let ghost = add(&s, None, names::Part, 6., 0.);
        s.dm.borrow_mut()
            .set_property(ghost, names::Transparency, Variant::Float(1.))
            .unwrap();
        add(&s, None, names::Part, 0., 30.);
        let view = square(&cam);
        assert_eq!(
            selection(&s, &view, view.rect, false, &[]),
            vec![front, hidden, ghost]
        );
        // Touching the edge of a part without reaching its centre does not take it.
        let edge = Rect::from_min_max(view.rect.min, view.rect.center() - egui::vec2(2., 2.));
        assert!(selection(&s, &view, edge, false, &[]).is_empty());
    }

    #[test]
    fn box_and_click_take_the_top_model_once() {
        let (s, front, cam) = fixture();
        let outer = add(&s, None, names::Model, 0., 0.);
        let inner = add(&s, Some(outer), names::Model, 0., 0.);
        let a = add(&s, Some(inner), names::Part, -6., 0.);
        let b = add(&s, Some(outer), names::Part, 6., 0.);
        let folder = add(&s, None, names::Folder, 0., 0.);
        let loose = add(&s, Some(folder), names::Part, 0., -20.);
        let view = square(&cam);
        assert_eq!(
            selection(&s, &view, view.rect, false, &[]),
            vec![front, outer, loose]
        );
        let dm = s.dm.borrow();
        for part in [a, b] {
            assert_eq!(selectable::owner(&dm, part), outer);
        }
        assert_eq!(selectable::owner(&dm, loose), loose);
    }

    #[test]
    fn locked_parts_are_neither_clicked_nor_boxed() {
        let (s, front, cam) = fixture();
        let behind = add(&s, None, names::Part, 0., -20.);
        let ray = square(&cam).ray(egui::pos2(200., 200.));
        assert_eq!(
            selectable::pick(&s.dm.borrow(), &[], ray).map(|h| h.0),
            Some(front)
        );
        s.dm.borrow_mut()
            .set_property(front, names::Locked, Variant::Bool(true))
            .unwrap();
        assert_eq!(
            selectable::pick(&s.dm.borrow(), &[], ray).map(|h| h.0),
            Some(behind)
        );
        let view = square(&cam);
        assert_eq!(selection(&s, &view, view.rect, false, &[]), vec![behind]);
    }

    #[test]
    fn shift_toggle_locked_filtered_and_single_undo() {
        let (mut s, id, cam) = fixture();
        let view = square(&cam);
        let root = s.dm.borrow().root();
        s.selection = vec![root];
        let ids = selection(&s, &view, view.rect, true, &[]);
        assert_eq!(ids, vec![root, id]);
        s.commit_box(ids);
        assert_eq!(selection(&s, &view, view.rect, true, &[]), vec![root]);
        s.undo();
        assert_eq!(s.selection, vec![root]);
        assert!(!s.history.can_undo());
        s.redo();
        assert_eq!(s.selection, vec![root, id]);
        assert!(!s.dirty);
        s.explorer_matches = Some(Default::default());
        assert!(selection(&s, &view, view.rect, false, &[]).is_empty());
        s.explorer_matches = None;
    }
}

#[test]
fn box_and_click_follow_the_pose() {
    use sentez_render::skinned::SkinnedDraw;
    use sentez_types::glam::{Mat4, Vec3};
    let mut s = EditorSession::new();
    s.insert("Part");
    let id = s.primary().unwrap();
    let dm = s.dm.borrow();
    let part = selectable::parts(&dm)
        .into_iter()
        .find(|p| p.id == id)
        .unwrap();
    let bytes = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../data/characters/default/UAL1_Standard.glb"
    ))
    .unwrap();
    let model = sentez_import::FormatRegistry::embedded()
        .import(
            "UAL1_Standard.glb",
            &bytes,
            &sentez_import::ImportContext::default(),
        )
        .unwrap();
    let asset = sentez_render::skinned::SkinnedAsset::from_model(&model, 0).unwrap();
    let shift = Vec3::new(500., 0., 0.);
    let draw = SkinnedDraw {
        pbr_maps: Default::default(),
        color_map: None,
        tint: sentez_types::glam::Vec3::ONE,
        opacity: 1.,
        cast_shadow: false,
        double_sided: true,
        id,
        palette: sentez_render::skinned::DrawTransform::Joints(vec![
            Mat4::from_translation(shift);
            asset.joint_count()
        ]),
        asset: std::sync::Arc::new(asset),
    };
    let posed = selectable::visible_bounds(&part, std::slice::from_ref(&draw));
    assert!(
        (posed.center.x - 500.).abs() < 10.,
        "{:?} stayed at the bind place",
        posed.center
    );
    assert_eq!(
        selectable::visible_bounds(&part, &[]).center,
        part.bounds().center
    );
}

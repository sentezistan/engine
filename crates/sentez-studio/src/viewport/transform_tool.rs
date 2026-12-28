use crate::gizmo::apply::{selected_starts, write_updates};
use crate::gizmo::frame::{frame, PartXf};
use crate::gizmo::joints::Markers;
use crate::gizmo::part_drag::{FreeDrag, Neighbours};
use crate::gizmo::{handle_at, handles, paint, Drag, Handle, Modifiers, Tool, View};
use crate::session::EditorSession;
use egui::{CursorIcon, Painter, PointerButton, Response, Ui};

/// Interaction state of the Move / Scale / Rotate gizmos inside the viewport.
#[derive(Default)]
pub struct TransformTool {
    drag: Option<Drag>,
    serial: u64,
    free: Option<FreeDrag>,
    near: Neighbours,
    pub(super) markers: Markers,
    joint_drag: Option<crate::gizmo::joints::JointDrag>,
}

pub(super) fn on_handle(s: &EditorSession, view: &View, pos: egui::Pos2) -> bool {
    if s.tool.handle_tools().is_empty() {
        return false;
    }
    let xfs = selected_starts(s)
        .into_iter()
        .map(|a| a.xf)
        .collect::<Vec<_>>();
    !xfs.is_empty() && handle_at(&handles::build(&xfs, s.pivot, s.tool, view), pos).is_some()
}

impl TransformTool {
    /// Draws and drives the gizmo; true while the pointer is over a handle or dragging one,
    /// so the viewport does not treat the click as a selection.
    pub fn show(
        &mut self,
        ui: &Ui,
        resp: &Response,
        painter: &Painter,
        view: &View,
        s: &mut EditorSession,
        scene: &sentez_render::scene::Scene,
    ) -> bool {
        let active = self.free.is_some() || self.joint_drag.is_some() || self.drag.is_some();
        let cancel = ui.input(|i| !i.focused || i.key_pressed(egui::Key::Escape));
        if cancel || s.tool == Tool::None || !ui.input(|i| i.pointer.primary_down()) {
            if active {
                if cancel {
                    s.cancel_gesture();
                } else {
                    s.end_gesture();
                }
            }
            self.free = None;
            self.joint_drag = None;
            self.drag = None;
        }
        if cancel {
            return false;
        }
        let marker = resp
            .hover_pos()
            .or(resp.interact_pointer_pos())
            .filter(|_| !s.is_playing())
            .and_then(|p| self.markers.pick(view.ray(p)));
        if let (Some(id), true) = (marker, resp.clicked_by(PointerButton::Primary)) {
            let additive = ui.input(|i| i.modifiers.shift || i.modifiers.command);
            s.select(id, additive);
        }
        if s.tool == Tool::None {
            return marker.is_some();
        }
        let mut starts = selected_starts(s);
        let shift = ui.input(|i| i.modifiers.shift);
        if resp.drag_started_by(PointerButton::Primary) {
            if let Some(pos) = ui.input(|i| i.pointer.press_origin()) {
                let ray = view.ray(pos);
                let shapes = handles::build(
                    &starts.iter().map(|a| a.xf).collect::<Vec<_>>(),
                    s.pivot,
                    s.tool,
                    view,
                );
                if handle_at(&shapes, pos).is_none() {
                    if let Some(id) = self.markers.pick(ray).filter(|_| !s.is_playing()) {
                        if !s.selection.contains(&id) {
                            s.select(id, shift);
                        }
                        self.serial += 1;
                        self.joint_drag = crate::gizmo::joints::JointDrag::begin(s, id, view, pos);
                    } else {
                        let hit = super::selectable::pick(&s.dm.borrow(), &scene.skinned, ray);
                        if let Some((id, t)) = hit {
                            if !starts.iter().any(|a| a.id == id) {
                                let owner = super::selectable::owner(&s.dm.borrow(), id);
                                s.select(owner, false);
                                starts = selected_starts(s)
                            }
                            self.serial += 1;
                            self.near = Neighbours::capture(scene, s, &starts);
                            self.free = Some(FreeDrag::new(
                                starts.clone(),
                                ray.origin + ray.dir * t,
                                scene,
                            ));
                        }
                    }
                }
            }
        }
        if let Some(drag) = &self.joint_drag {
            if let Some(p) = resp.interact_pointer_pos() {
                drag.update(s, view, p, shift, self.serial);
            }
            return true;
        }
        if let Some(f) = &mut self.free {
            if let Some(p) = resp.interact_pointer_pos() {
                if let Some(u) = f.update(
                    view.ray(p),
                    &s.snap,
                    shift,
                    &self.near,
                    starts.first().map_or(0., |a| {
                        view.world_per_px(a.xf.position)
                            * crate::config::viewport_metrics().snap_distance_px
                    }),
                ) {
                    write_updates(s, Tool::Move, self.serial, &u)
                }
            }
            return true;
        }

        if s.tool.handle_tools().is_empty() || starts.is_empty() {
            self.drag = None;
            return marker.is_some();
        }
        let xfs: Vec<PartXf> = starts.iter().map(|p| p.xf).collect();
        let shapes = handles::build(&xfs, s.pivot, s.tool, view);
        let pointer = resp.hover_pos().or(resp.interact_pointer_pos());
        let hover: Option<Handle> = match (&self.drag, pointer) {
            (None, Some(p)) => handle_at(&shapes, p),
            _ => None,
        };

        if resp.drag_started_by(PointerButton::Primary) && self.drag.is_none() {
            let origin = ui.input(|i| i.pointer.press_origin());
            if let Some((h, at)) = origin.and_then(|p| handle_at(&shapes, p).map(|h| (h, p))) {
                self.serial += 1;
                self.near = if starts
                    .iter()
                    .all(|a| a.xf.size == sentez_types::glam::Vec3::ZERO)
                {
                    Neighbours::default()
                } else {
                    Neighbours::capture(scene, s, &starts)
                };
                self.drag = Drag::begin(h, s.pivot, starts, view, at);
            }
        }
        if let Some(d) = &mut self.drag {
            if let (true, Some(p)) = (
                resp.dragged_by(PointerButton::Primary),
                resp.interact_pointer_pos(),
            ) {
                let mods = ui.input(|i| Modifiers {
                    alt: i.modifiers.alt,
                    ctrl: i.modifiers.command,
                });
                let mut snap = s.snap;
                if shift {
                    snap.move_on = false;
                    snap.rotate_on = false;
                }
                let mut updates = d.update(view, p, mods, &snap);
                if matches!(d.handle.tool, Tool::Move | Tool::Scale) {
                    d.amount *= self.near.constrain(
                        &d.parts,
                        &mut updates,
                        if shift {
                            0.
                        } else {
                            view.world_per_px(d.frame.origin)
                                * crate::config::viewport_metrics().snap_distance_px
                        },
                    );
                }
                write_updates(s, d.handle.tool, self.serial, &updates);
            }
        }
        if resp.drag_stopped() && self.drag.is_some() {
            s.end_gesture();
            self.drag = None;
        }

        let active = self.drag.is_some();
        if active {
            ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        } else if hover.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::Grab);
        }
        let first_tool = s.tool.handle_tools().first().copied().unwrap_or(s.tool);
        let pivot = frame(&xfs, s.pivot, first_tool).and_then(|f| view.project(f.origin));
        let ticks = (s.snap.rotate_on && !shift).then_some(s.snap.rotate_step);
        paint::paint(
            painter,
            view,
            &shapes,
            hover,
            self.drag.as_ref(),
            pivot,
            ticks,
        );
        active || hover.is_some() || marker.is_some()
    }
}

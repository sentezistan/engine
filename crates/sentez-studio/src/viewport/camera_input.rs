use crate::session::EditorSession;
use egui::{Context, PointerButton as B, Response, Ui};
use sentez_render::{style, Camera, Scene};
use sentez_types::glam::{Vec2, Vec3};

#[derive(Default)]
pub struct Controls {
    cursor: sentez_runtime::play::cursor::Cursor,
    depth: Option<f32>,
    pub(super) turned_with_secondary: bool,
    gate: sentez_runtime::play::key_gate::KeyGate<egui::Key>,
    pub seen: bool,
    game_input: Option<egui::Id>,
}
impl Controls {
    pub(super) fn orbit_distance(&self) -> f32 {
        self.depth
            .unwrap_or_else(|| crate::config::viewport_metrics().focus_distance)
    }
    pub fn release(&mut self, ctx: &Context, s: &EditorSession) {
        self.turned_with_secondary = false;
        self.cursor.release(ctx);
        self.gate.reset();
        if let Some(id) = self.game_input.take() {
            sentez_runtime::play::input::deactivate(ctx, id, s.play.as_ref().map(|p| &p.runtime));
        }
    }
    pub fn pointer(
        &mut self,
        ui: &Ui,
        resp: &Response,
        s: &EditorSession,
        game: bool,
    ) -> (egui::Vec2, bool) {
        self.seen = true;
        if game && s.play.as_ref().is_some_and(|p| !p.paused) {
            self.game_input = ui.input(|i| i.focused).then_some(resp.id);
        } else if self.game_input.is_some() {
            self.release(ui.ctx(), s);
        }
        let mode = s
            .play
            .as_ref()
            .filter(|p| game && !p.paused)
            .and_then(|p| p.runtime.cursor().ok())
            .map(|(_, mode)| mode);
        if ui.input(|i| i.pointer.button_pressed(B::Secondary) || !i.focused) {
            self.turned_with_secondary = false;
        }
        let captured = self.cursor.is_grabbed();
        match self.cursor.pointer(ui, resp, mode.as_deref(), game) {
            Some(drag) => {
                // Locked pointers can turn the camera without moving the screen cursor.
                if captured
                    && !game
                    && drag.button == Some(B::Secondary)
                    && drag.delta != egui::Vec2::ZERO
                {
                    self.turned_with_secondary = true;
                }
                (
                    if game || captured {
                        drag.delta
                    } else {
                        egui::Vec2::ZERO
                    },
                    !game && drag.button == Some(B::Middle),
                )
            }
            None => Default::default(),
        }
    }
    fn integrate(&mut self, cam: &mut Camera, velocity: Vec3, dt: f32) -> bool {
        cam.eye += velocity * dt.clamp(0., style().camera.max_dt);
        velocity != Vec3::ZERO
    }
    pub fn update(
        &mut self,
        ui: &Ui,
        resp: &Response,
        cam: &mut Camera,
        s: &mut EditorSession,
        scene: &Scene,
        (d, pan): (egui::Vec2, bool),
    ) {
        let c = &style().camera;
        let size = Vec2::new(resp.rect.width(), resp.rect.height()).max(Vec2::ONE);
        if d != egui::Vec2::ZERO {
            if pan {
                let depth = self.depth.unwrap_or(c.insert_distance);
                let scale = depth * (cam.fov_degrees.to_radians() / 2.).tan() * 2. / size.y;
                cam.eye += (cam.right().cross(cam.forward()) * d.y - cam.right() * d.x)
                    * scale
                    * c.pan_speed;
            } else {
                cam.look(d.x, d.y);
            }
        }
        let keyboard = !ui.ctx().wants_keyboard_input() && !ui.memory(|m| m.any_popup_open());
        let active = (resp.hovered() || self.cursor.is_grabbed()) && keyboard;
        let (target, dt, focus) = ui.input(|i| {
            use egui::Key::*;
            let blocked = sentez_runtime::play::key_gate::blocks_movement(&i.modifiers);
            let pressed = i
                .events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } => Some(*key),
                    _ => None,
                })
                .collect();
            if i.focused && active {
                self.gate.step(&i.keys_down, &pressed, blocked);
            } else {
                self.gate.reset();
            }
            let held = self.gate.effective();
            let ax = |p, n| (held.contains(&p) as i32 - held.contains(&n) as i32) as f32;
            let mut v = Vec3::ZERO;
            if active && i.focused {
                v = (cam.right() * ax(D, A) + Vec3::Y * ax(E, Q) + cam.forward() * ax(W, S))
                    .normalize_or_zero()
                    * c.move_speed;
                if i.modifiers.shift && !pan {
                    v *= c.fast_multiplier;
                }
            }
            if i.focused && resp.hovered() && i.raw_scroll_delta.y != 0. {
                let p = i.pointer.hover_pos().unwrap_or(resp.rect.center()) - resp.rect.min;
                let ray = cam.ray(Vec2::new(p.x, p.y), size);
                let mut step = i.raw_scroll_delta.y * c.scroll_zoom * c.zoom_scale;
                if let Some((_, distance)) =
                    sentez_render::pick::pick(scene, ray).filter(|(_, d)| *d > c.near)
                {
                    let room = (distance - c.near).max(0.);
                    step = step.min(room / c.margin);
                    self.depth = Some(((distance - step) * ray.dir.dot(cam.forward())).max(c.near));
                }
                cam.eye += ray.dir * step;
            }
            (
                v,
                i.unstable_dt,
                keyboard && i.focused && !blocked && pressed.contains(&F),
            )
        });
        if std::mem::take(&mut s.focus_request) || focus {
            let parts = crate::gizmo::apply::selected_starts(s);
            let points = parts
                .iter()
                .flat_map(|p| super::outline::Bounds::from_transform(p.xf).vertices());
            if let Some((eye, depth)) = frame_selection(cam, size, points) {
                self.depth = Some(depth);
                cam.eye = eye;
                ui.ctx().request_repaint();
            }
        }
        if self.integrate(cam, target, dt) {
            ui.ctx().request_repaint();
        }
        s.insert_point = cam.eye + cam.forward() * c.insert_distance;
    }
}
fn frame_selection(
    cam: &Camera,
    size: Vec2,
    points: impl Iterator<Item = Vec3> + Clone,
) -> Option<(Vec3, f32)> {
    let (lo, hi) = points.clone().fold(
        (Vec3::splat(f32::INFINITY), Vec3::splat(f32::NEG_INFINITY)),
        |(lo, hi), p| (lo.min(p), hi.max(p)),
    );
    if !lo.is_finite() || !hi.is_finite() {
        return None;
    }
    let center = (lo + hi) / 2.;
    let c = &style().camera;
    let slope = (cam.fov_degrees.to_radians() / 2.).tan();
    let forward = cam.forward();
    let right = cam.right();
    let up = right.cross(forward);
    let depth = points
        .map(|p| {
            let v = p - center;
            let span = (v.dot(right).abs() * size.y / size.x).max(v.dot(up).abs());
            (span * c.margin / slope).max(c.near) - v.dot(forward)
        })
        .fold(crate::config::viewport_metrics().focus_distance, f32::max)
        + c.near;
    Some((center - forward * depth, depth))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hiding_viewport_cancels_capture_and_held_keys() {
        let ctx = Context::default();
        let mut ctl = Controls::default();
        let held = [egui::Key::W].into_iter().collect();
        ctl.gate.step(&held, &held, false);
        let pos = egui::Pos2::ZERO;
        ctl.cursor
            .capture(&ctx, true, Some((pos, pos, Some(B::Secondary))), Some(pos));
        assert!(ctl.cursor.is_grabbed());
        ctl.release(&ctx, &EditorSession::new());
        assert!(!ctl.cursor.is_grabbed());
        ctl.gate.step(&held, &Default::default(), false);
        assert!(ctl.gate.effective().is_empty());
    }
    #[test]
    fn keys_move_without_glide() {
        let mut ctl = Controls::default();
        let mut cam = Camera::default();
        let start = cam.eye;
        assert!(ctl.integrate(&mut cam, Vec3::X * 20., 0.02));
        assert!(cam.eye.distance(start + Vec3::X * 0.4) < 0.0001);
        let stopped = cam.eye;
        assert!(!ctl.integrate(&mut cam, Vec3::ZERO, 0.02));
        assert_eq!(cam.eye, stopped);
    }
    #[test]
    fn integration() {
        fn run(times: &[f32]) -> Camera {
            let mut c = Camera::default();
            let mut ctl = Controls::default();
            for &dt in times {
                c.look(100. * dt, 10. * dt);
                ctl.integrate(&mut c, Vec3::X * 20., dt);
            }
            c
        }
        let a = run(&[0.02; 10]);
        let b = run(&[0.01, 0.03].repeat(5));
        assert!(a.eye.distance(b.eye) < 0.0001 && (a.yaw - b.yaw).abs() < 0.0001);
        assert_eq!(run(&[10.]).eye, run(&[style().camera.max_dt]).eye);
    }
}

#[test]
fn focus_fits_rotated_parts_across_aspects() {
    use crate::gizmo::frame::PartXf;
    let points = super::outline::Bounds::from_transform(PartXf {
        position: Vec3::X * 24.,
        rotation: sentez_types::glam::Mat3::from_rotation_y(0.6),
        size: Vec3::new(30., 2., 4.),
    })
    .vertices();
    for size in [Vec2::new(320., 900.), Vec2::new(1200., 500.)] {
        let mut cam = Camera::default();
        cam.eye = frame_selection(&cam, size, points.into_iter()).unwrap().0;
        for p in points {
            let px = cam.world_to_screen(p, size).unwrap();
            assert!(px.cmpge(Vec2::ZERO).all() && px.cmple(size).all());
        }
        assert!(
            cam.world_to_screen(Vec3::X * 24., size)
                .unwrap()
                .distance(size / 2.)
                < 0.01
        );
    }
}

#[test]
fn focus_shortcut_from_explorer_without_viewport_hover() {
    use sentez_types::names;
    let mut s = EditorSession::new();
    let mut dm = s.dm.borrow_mut();
    let p = dm.create(names::Part).unwrap();
    let ws = dm.get_service(names::Workspace).unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    let scene = sentez_render::extract(&dm);
    drop(dm);
    s.select(p, false);
    let ctx = Context::default();
    let mut ctl = Controls::default();
    let mut cam = Camera::default();
    let mut raw = egui::RawInput::default();
    raw.events.push(egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    });
    let _ = ctx.run(raw, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let resp = ui.allocate_response(egui::vec2(800., 600.), egui::Sense::click());
            assert!(!resp.hovered());
            ctl.update(ui, &resp, &mut cam, &mut s, &scene, Default::default());
        });
    });
    assert!(ctl.depth.is_some());
    assert_eq!(ctl.orbit_distance(), ctl.depth.unwrap());
    let framed = cam.eye;
    assert_ne!(framed, Camera::default().eye, "F frames in the same frame");
    ctl.integrate(&mut cam, Vec3::ZERO, 0.02);
    assert_eq!(cam.eye, framed);
}

#[test]
fn shift_look_never_pans_or_jumps_on_press() {
    use egui::{pos2, Event, RawInput};
    let s = EditorSession::new();
    let ctx = Context::default();
    let mut ctl = Controls::default();
    for i in 0..3 {
        let pos = pos2(40. + i as f32 * 10., 50.);
        let mut raw = RawInput::default();
        raw.modifiers.shift = true;
        raw.events.push(Event::PointerMoved(pos));
        if i == 1 {
            raw.events.push(Event::PointerButton {
                pos,
                button: B::Secondary,
                pressed: true,
                modifiers: raw.modifiers,
            });
        }
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let resp =
                    ui.allocate_response(egui::vec2(300., 200.), egui::Sense::click_and_drag());
                let (d, pan) = ctl.pointer(ui, &resp, &s, false);
                assert!(!pan);
                if i == 1 {
                    assert_eq!(d, egui::Vec2::ZERO);
                }
                if i == 2 {
                    assert_ne!(d, egui::Vec2::ZERO);
                    assert!(ctl.turned_with_secondary);
                }
            });
        });
    }
}

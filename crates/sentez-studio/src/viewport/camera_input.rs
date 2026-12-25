use crate::session::EditorSession;
use egui::{Context, PointerButton as B, Response, Ui};
use sentez_render::{style, Camera, Scene};
use sentez_types::glam::{Vec2, Vec3};

#[derive(Default)]
pub struct Controls {
    cursor: sentez_runtime::play::cursor::Cursor,
    velocity: Vec3,
    remaining: Vec3,
    gate: sentez_runtime::play::key_gate::KeyGate<egui::Key>,
    pub seen: bool,
    game_input: Option<egui::Id>,
}
impl Controls {
    pub fn release(&mut self, ctx: &Context, s: &EditorSession) {
        self.cursor.release(ctx);
        self.velocity = Vec3::ZERO;
        self.remaining = Vec3::ZERO;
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
        let shift = ui.input(|i| i.modifiers.shift);
        match self.cursor.pointer(ui, resp, mode.as_deref(), game) {
            Some(drag) => (
                drag.delta,
                !game && (shift || drag.button == Some(B::Middle)),
            ),
            None => Default::default(),
        }
    }
    fn integrate(&mut self, cam: &mut Camera, target: Vec3, dt: f32) -> bool {
        let c = &style().camera;
        let dt = dt.clamp(0., c.max_dt);
        let rate = if target == Vec3::ZERO {
            c.damping
        } else {
            c.acceleration
        };
        let diff = self.velocity - target;
        let decay = (-rate * dt).exp();
        cam.eye += target * dt + diff * ((1. - decay) / rate);
        self.velocity = target + diff * decay;
        let offset = self.remaining * (1. - (-c.transition * dt).exp());
        cam.eye += offset;
        self.remaining -= offset;
        if self.remaining.length() < c.settle {
            cam.eye += self.remaining;
            self.remaining = Vec3::ZERO;
        }
        if self.velocity.length() < c.settle {
            self.velocity = Vec3::ZERO;
        }
        self.velocity != Vec3::ZERO || self.remaining != Vec3::ZERO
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
            self.remaining = Vec3::ZERO;
            if pan {
                cam.eye +=
                    (cam.right().cross(cam.forward()) * d.y - cam.right() * d.x) * c.pan_speed;
            } else {
                cam.look(d.x, d.y);
            }
        }
        let active =
            (resp.hovered() || self.cursor.is_grabbed()) && !ui.ctx().wants_keyboard_input();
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
            if resp.hovered() && i.raw_scroll_delta.y != 0. {
                let p = i.pointer.hover_pos().unwrap_or(resp.rect.center()) - resp.rect.min;
                self.remaining += cam.ray(Vec2::new(p.x, p.y), size).dir
                    * i.raw_scroll_delta.y
                    * c.scroll_zoom
                    * c.zoom_scale;
            }
            (v, i.unstable_dt, active && !blocked && i.key_pressed(F))
        });
        if std::mem::take(&mut s.focus_request) || focus {
            let dm = s.dm.borrow();
            let mut lo = Vec3::splat(f32::INFINITY);
            let mut hi = -lo;
            for p in scene.cpu_parts().filter(|p| {
                p.transparency < 1.
                    && s.selection
                        .iter()
                        .any(|id| p.id == *id || dm.is_descendant_of(p.id, *id))
            }) {
                let r = p.cframe.rotation;
                let h = p.size.to_glam() / 2.0;
                let ext = r.x_axis.abs() * h.x + r.y_axis.abs() * h.y + r.z_axis.abs() * h.z;
                let center = p.cframe.position.to_glam();
                lo = lo.min(center - ext);
                hi = hi.max(center + ext);
            }
            if lo.is_finite() {
                let angle =
                    ((cam.fov_degrees.to_radians() / 2.0).tan() * (size.x / size.y).min(1.)).atan();
                self.velocity = Vec3::ZERO;
                self.remaining = (lo + hi) / 2.0
                    - cam.forward() * ((hi - lo).length() / 2.0 * c.margin / angle.sin() + c.near)
                    - cam.eye;
            }
        }
        if self.integrate(cam, target, dt) {
            ui.ctx().request_repaint();
        }
        s.insert_point = cam.eye + cam.forward() * c.insert_distance;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn hiding_viewport_cancels_capture_motion_and_held_keys() {
        let ctx = Context::default();
        let mut ctl = Controls {
            velocity: Vec3::X,
            remaining: Vec3::Y,
            ..Default::default()
        };
        let held = [egui::Key::W].into_iter().collect();
        ctl.gate.step(&held, &held, false);
        let pos = egui::Pos2::ZERO;
        ctl.cursor
            .capture(&ctx, true, Some((pos, pos, Some(B::Secondary))), Some(pos));
        assert!(ctl.cursor.is_grabbed());
        ctl.release(&ctx, &EditorSession::new());
        assert!(!ctl.cursor.is_grabbed());
        assert_eq!((ctl.velocity, ctl.remaining), (Vec3::ZERO, Vec3::ZERO));
        ctl.gate.step(&held, &Default::default(), false);
        assert!(ctl.gate.effective().is_empty());
    }
    #[test]
    fn integration() {
        fn run(times: &[f32]) -> Camera {
            let mut c = Camera::default();
            let mut ctl = Controls {
                remaining: Vec3::Z,
                ..Default::default()
            };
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

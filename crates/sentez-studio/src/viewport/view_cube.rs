//! The orientation cube: shows where the camera looks and turns it to a clicked face.

use crate::{config::Rgb, ui::rgb};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2};
use sentez_render::camera::Camera;
use sentez_types::glam::Vec3;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Style {
    size: f32,
    margin: f32,
    half_edge: f32,
    corner: f32,
    face: Rgb,
    face_hover: Rgb,
    edge: Rgb,
    text: Rgb,
    opacity: u8,
    font_size: f32,
    axis_length: f32,
    axis_stroke: f32,
    x: Rgb,
    y: Rgb,
    z: Rgb,
    arrow_offset: f32,
    arrow_size: f32,
    arrow_hit: f32,
    arrow: Rgb,
    duration: f32,
    axes: Vec<String>,
    faces: Vec<String>,
    /// Radians or studs of outside camera motion that end a turn.
    drift: f32,
}

static STYLE: LazyLock<Style> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../../data/config/view_cube.toml")).unwrap()
});

/// Outward normal, right and up of each face, in the order of `faces`.
const FACES: &[(Vec3, Vec3, Vec3)] = &[
    (Vec3::X, Vec3::NEG_Z, Vec3::Y),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::X, Vec3::NEG_Z),
    (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
];

struct Turn {
    pivot: Vec3,
    distance: f32,
    from: (f32, f32),
    to: (f32, f32),
    start: f64,
    last: (Vec3, f32, f32),
}

#[derive(Default)]
pub(super) struct ViewCube {
    turn: Option<Turn>,
}

pub(super) fn area(viewport: Rect) -> Rect {
    let s = &*STYLE;
    Rect::from_min_size(
        Pos2::new(
            viewport.right() - s.size - s.margin,
            viewport.top() + s.margin,
        ),
        Vec2::splat(s.size),
    )
}

fn project(camera: &Camera, center: Pos2, v: Vec3) -> Pos2 {
    let v = camera.view().transform_vector3(v);
    center + egui::vec2(v.x, -v.y) * STYLE.half_edge
}

fn outline(camera: &Camera, center: Pos2, face: usize) -> Vec<Pos2> {
    let (n, u, v) = FACES[face];
    let c = STYLE.corner;
    [
        (-1., -c),
        (-c, -1.),
        (c, -1.),
        (1., -c),
        (1., c),
        (c, 1.),
        (-c, 1.),
        (-1., c),
    ]
    .map(|(a, b)| project(camera, center, n + u * a + v * b))
    .to_vec()
}

fn facing(camera: &Camera, face: usize) -> f32 {
    camera.view().transform_vector3(FACES[face].0).z
}

fn inside(points: &[Pos2], p: Pos2) -> bool {
    let mut sign = 0.0;
    (0..points.len()).all(|i| {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross * sign < 0. {
            return false;
        }
        if cross != 0. {
            sign = cross;
        }
        true
    })
}

/// The visible face under `p`.
fn face_at(camera: &Camera, area: Rect, p: Pos2) -> Option<usize> {
    (0..FACES.len())
        .filter(|&f| facing(camera, f) > f32::EPSILON)
        .find(|&f| inside(&outline(camera, area.center(), f), p))
}

/// Yaw and pitch that look straight at the face with outward normal `n`.
fn look_at_face(camera: &Camera, n: Vec3) -> (f32, f32) {
    let limit = sentez_render::style().camera.pitch_limit;
    if n.y.abs() > n.x.abs().max(n.z.abs()) {
        let quarter = std::f32::consts::FRAC_PI_2;
        let yaw = (camera.yaw / quarter).round() * quarter;
        return (yaw, -limit * n.y.signum());
    }
    (n.x.atan2(n.z), 0.)
}

impl ViewCube {
    fn start(&mut self, camera: &Camera, normal: Vec3, distance: f32, now: f64) {
        self.turn = Some(Turn {
            pivot: camera.eye + camera.forward() * distance,
            distance,
            from: (camera.yaw, camera.pitch),
            to: look_at_face(camera, normal),
            start: now,
            last: (camera.eye, camera.yaw, camera.pitch),
        });
    }

    /// Advances a running turn; any other camera input ends it.
    pub fn animate(&mut self, camera: &mut Camera, now: f64) -> bool {
        let Some(turn) = &mut self.turn else {
            return false;
        };
        // The DataModel round trip perturbs the last bits, so compare with a tolerance.
        let (eye, yaw, pitch) = turn.last;
        let drift =
            eye.distance(camera.eye) + (yaw - camera.yaw).abs() + (pitch - camera.pitch).abs();
        if drift > STYLE.drift {
            self.turn = None;
            return false;
        }
        let t = (((now - turn.start) as f32) / STYLE.duration).clamp(0., 1.);
        let k = egui::emath::easing::cubic_in_out(t);
        let tau = std::f32::consts::TAU;
        let turned = (turn.to.0 - turn.from.0 + tau / 2.).rem_euclid(tau) - tau / 2.;
        camera.yaw = turn.from.0 + turned * k;
        camera.pitch = turn.from.1 + (turn.to.1 - turn.from.1) * k;
        camera.eye = turn.pivot - camera.forward() * turn.distance;
        turn.last = (camera.eye, camera.yaw, camera.pitch);
        if t >= 1. {
            self.turn = None;
        }
        true
    }

    /// Draws the cube; a click turns the camera about the point `distance` ahead of it.
    pub fn show(
        &mut self,
        ui: &Ui,
        painter: &Painter,
        viewport: Rect,
        camera: &Camera,
        distance: f32,
    ) {
        let s = &*STYLE;
        let area = area(viewport);
        let center = area.center();
        let (pointer, clicked, now) =
            ui.input(|i| (i.pointer.hover_pos(), i.pointer.primary_clicked(), i.time));
        let hover = pointer.filter(|p| area.contains(*p));
        let tint = |c: Rgb| {
            let c = rgb(c);
            Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), s.opacity)
        };
        let origin = Vec3::splat(-1.);
        for (i, axis) in Vec3::AXES.into_iter().enumerate() {
            let color = rgb([s.x, s.y, s.z][i]);
            let end = project(camera, center, origin + axis * (s.axis_length * 2.));
            painter.line_segment(
                [project(camera, center, origin), end],
                Stroke::new(s.axis_stroke, color),
            );
            painter.text(
                end,
                Align2::CENTER_CENTER,
                &s.axes[i],
                FontId::proportional(s.font_size),
                color,
            );
        }
        let over = hover.and_then(|p| face_at(camera, area, p));
        for &(n, u, v) in FACES {
            if camera.view().transform_vector3(n).z <= f32::EPSILON {
                continue;
            }
            let quad = [-u - v, u - v, u + v, -u + v]
                .map(|corner| project(camera, center, n + corner))
                .to_vec();
            painter.add(Shape::convex_polygon(quad, tint(s.edge), Stroke::NONE));
        }
        for face in 0..FACES.len() {
            let depth = facing(camera, face);
            if depth <= f32::EPSILON {
                continue;
            }
            let fill = if over == Some(face) {
                s.face_hover
            } else {
                s.face
            };
            painter.add(Shape::convex_polygon(
                outline(camera, center, face),
                tint(fill),
                Stroke::new(s.axis_stroke, rgb(s.edge)),
            ));
            painter.text(
                project(camera, center, FACES[face].0),
                Align2::CENTER_CENTER,
                &s.faces[face],
                FontId::proportional(s.font_size * depth.sqrt()),
                rgb(s.text),
            );
        }
        let mut target = over.map(|f| FACES[f].0);
        if camera.forward().abs().max_element()
            > sentez_render::style().camera.pitch_limit.sin() - s.drift
        {
            let right = camera.right();
            let up = right.cross(camera.forward());
            for (offset, normal) in [
                (egui::vec2(-1., 0.), -right),
                (egui::vec2(1., 0.), right),
                (egui::vec2(0., -1.), up),
                (egui::vec2(0., 1.), -up),
            ] {
                let at = center + offset * s.arrow_offset;
                let side = egui::vec2(-offset.y, offset.x);
                let hovered = hover.is_some_and(|p| {
                    Rect::from_center_size(at, Vec2::splat(s.arrow_hit)).contains(p)
                });
                if hovered {
                    target = Some(normal);
                }
                let base = at - offset * s.arrow_size;
                painter.add(Shape::convex_polygon(
                    vec![
                        at + offset * s.arrow_size,
                        base + side * s.arrow_size,
                        base - side * s.arrow_size,
                    ],
                    rgb(if hovered { s.face_hover } else { s.arrow }),
                    Stroke::NONE,
                ));
            }
        }
        if let Some(normal) = target {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if clicked {
                self.start(camera, normal, distance, now);
            }
        }
        if self.turn.is_some() {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(yaw: f32, pitch: f32) -> Camera {
        Camera {
            eye: Vec3::Z * 10.,
            yaw,
            pitch,
            ..Camera::default()
        }
    }

    #[test]
    fn hit_is_the_visible_face_in_the_corner_area() {
        let viewport = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 600.));
        let area = area(viewport);
        assert!(viewport.contains_rect(area));
        assert!(area.center().x > viewport.center().x && area.center().y < viewport.center().y);
        // Looking down -Z shows the +Z face, which is Roblox's Back.
        assert_eq!(face_at(&camera(0., 0.), area, area.center()), Some(4));
        assert_eq!(face_at(&camera(0., 0.), area, area.left_top()), None);
    }

    #[test]
    fn a_clicked_face_turns_the_camera_around_the_same_point() {
        for &(n, _, _) in FACES {
            let mut cam = camera(0.6, -0.35);
            let pivot = cam.eye + cam.forward() * 20.;
            let mut cube = ViewCube::default();
            cube.start(&cam, n, 20., 0.);
            assert!(cube.animate(&mut cam, 0.1));
            assert!(cube.animate(&mut cam, 10.));
            assert!(cam.forward().dot(-n) > 0.999, "{n:?} {:?}", cam.forward());
            assert!((cam.eye + cam.forward() * 20.).distance(pivot) < 0.001);
            assert!(!cube.animate(&mut cam, 11.));
        }
    }

    #[test]
    fn moving_the_camera_ends_the_turn() {
        let mut cam = camera(0., 0.);
        let mut cube = ViewCube::default();
        cube.start(&cam, Vec3::Y, 20., 0.);
        cam.eye += Vec3::X;
        assert!(!cube.animate(&mut cam, 0.1));
        assert_eq!(cam.pitch, 0.);
    }

    #[test]
    fn a_click_on_the_cube_never_reaches_the_scene() {
        let ctx = egui::Context::default();
        let mut viewport = crate::viewport::Viewport::default();
        let mut s = crate::session::EditorSession::new();
        let selected = s.dm.borrow().root();
        s.selection = vec![selected];
        let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 600.));
        let mut at = Pos2::ZERO;
        let mut time = 0.;
        let mut frame = |viewport: &mut crate::viewport::Viewport, events: Vec<egui::Event>| {
            time += 0.2;
            let input = egui::RawInput {
                time: Some(time),
                screen_rect: Some(screen),
                events,
                ..Default::default()
            };
            let mut rect = Rect::NOTHING;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    rect = ui.available_rect_before_wrap();
                    viewport.show(ui, &mut s);
                });
            });
            rect
        };
        let cube = area(frame(&mut viewport, Vec::new()));
        let face = (0..FACES.len())
            .max_by(|&a, &b| facing(&viewport.camera, a).total_cmp(&facing(&viewport.camera, b)))
            .unwrap();
        at += project(&viewport.camera, cube.center(), FACES[face].0).to_vec2();
        let before = (viewport.camera.yaw, viewport.camera.pitch);
        for pressed in [true, false] {
            frame(
                &mut viewport,
                vec![
                    egui::Event::PointerMoved(at),
                    egui::Event::PointerButton {
                        pos: at,
                        button: egui::PointerButton::Primary,
                        pressed,
                        modifiers: Default::default(),
                    },
                ],
            );
        }
        for _ in 0..4 {
            frame(&mut viewport, Vec::new());
        }
        assert_ne!(before, (viewport.camera.yaw, viewport.camera.pitch));
        assert_eq!(s.selection, vec![selected]);
    }
}

//! The orientation cube: shows where the camera looks and turns it to a clicked face.

use crate::{config::Rgb, ui::rgb};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2};
use sentez_render::camera::Camera;
use sentez_types::glam::Vec3;
mod embedded;
mod fallback;
mod mesh;
use sentez_types::glam::{Mat3, Quat};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Style {
    size: f32,
    /// Distance of the square's left edge from the viewport's right edge.
    right: f32,
    top: f32,
    /// Raises the cube within its square.
    lift: f32,
    half_edge: f32,
    /// Radius of the rounded edges and corners, as a fraction of the half edge.
    corner_radius: f32,
    corner_segments: u8,
    /// Distance of the eye from the cube's centre in half edges; smaller is stronger perspective.
    eye_distance: f32,
    /// Direction towards the light in view space, used to tell the faces apart.
    light: (f32, f32, f32),
    face: Rgb,
    face_shade: Rgb,
    face_hover: Rgb,
    outline: Rgb,
    outline_stroke: f32,
    text: Rgb,
    font_size: f32,
    /// Height of the lettering on a face, as a fraction of the half edge.
    text_height: f32,
    text_width: f32,
    text_anchor: f32,
    axis_font_size: f32,
    axis_mid: [[f32; 3]; 3],
    axis_unit: f32,
    axis_half: f32,
    mesh_scale: f32,
    ambient: f32,
    diffuse: f32,
    body: Rgb,
    body_alpha: u8,
    decal_alpha: u8,
    normal_epsilon: f32,
    depth_epsilon: f32,
    edge_epsilon: f32,
    bevel: f32,
    arrow_threshold: f32,
    arrow_tip: f32,
    pole_threshold: f32,
    axis_stroke: f32,
    x: Rgb,
    y: Rgb,
    z: Rgb,
    arrow_offset: f32,
    arrow_size: f32,
    arrow_hit: f32,
    touch_arrow_hit: f32,
    arrow: Rgb,
    arrow_hover: Rgb,
    duration: f32,
    axes: Vec<String>,
    faces: Vec<String>,
    /// Radians or studs of outside camera motion that end a turn.
    drift: f32,
}

static STYLE: LazyLock<Style> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/studio/view_cube.toml"
    ))
    .expect(file!())
});

/// Outward normal, right and up of each face, in the order of `faces`.
const FACES: &[(Vec3, Vec3, Vec3)] = &[
    (Vec3::X, Vec3::NEG_Z, Vec3::Y),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::X, Vec3::NEG_Z),
    (Vec3::NEG_Y, Vec3::NEG_X, Vec3::NEG_Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
];

struct Turn {
    pivot: Vec3,
    distance: f32,
    from: Quat,
    to: Quat,
    start: f64,
    last: (Vec3, f32, f32),
}

#[derive(Default)]
pub(super) struct ViewCube {
    turn: Option<Turn>,
    model: std::cell::OnceCell<Option<embedded::Model>>,
}

pub(super) fn area(viewport: Rect) -> Rect {
    let s = &*STYLE;
    Rect::from_min_size(
        Pos2::new(viewport.right() - s.right, viewport.top() + s.top),
        Vec2::splat(s.size),
    )
}

fn arrow_size(touch: bool) -> f32 {
    if touch {
        STYLE.touch_arrow_hit
    } else {
        STYLE.arrow_hit
    }
}

pub(super) fn interaction_area(viewport: Rect, camera: &Camera, touch: bool) -> Rect {
    let body = area(viewport);
    if camera.forward().abs().max_element() <= STYLE.arrow_threshold {
        return body;
    }
    let radius = STYLE.arrow_offset + arrow_size(touch) * 0.5;
    body.union(Rect::from_center_size(
        cube_center(body),
        Vec2::splat(radius * 2.),
    ))
    .intersect(viewport)
}

fn cube_center(area: Rect) -> Pos2 {
    area.center() - egui::vec2(0.0, STYLE.lift)
}

fn inside(points: &[Pos2], p: Pos2) -> bool {
    let mut sign = 0.0;
    (0..points.len()).all(|i| {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross.abs() <= STYLE.edge_epsilon {
            return true;
        }
        if cross * sign < 0. {
            return false;
        }
        sign = cross;
        true
    })
}

fn cardinal(v: Vec3) -> Vec3 {
    Vec3::AXES
        .into_iter()
        .max_by(|a, b| a.dot(v).abs().total_cmp(&b.dot(v).abs()))
        .map(|axis| axis * axis.dot(v).signum())
        .unwrap()
}

fn orientation(back: Vec3, up: Vec3) -> Quat {
    let right = up.cross(back).normalize();
    Quat::from_mat3(&Mat3::from_cols(right, back.cross(right), back))
}
impl ViewCube {
    fn start(&mut self, camera: &Camera, normal: Vec3, distance: f32, now: f64) {
        self.turn = Some(Turn {
            pivot: camera.eye + camera.forward() * distance,
            distance,
            from: orientation(-camera.forward(), Vec3::Y),
            to: orientation(
                normal.normalize(),
                if normal.y.abs() > STYLE.pole_threshold {
                    Vec3::NEG_Z
                } else {
                    Vec3::Y
                },
            ),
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
        let rotation = turn.from.slerp(turn.to, t * t * (3. - 2. * t));
        let back = rotation * Vec3::Z;
        let right = rotation * Vec3::X;
        camera.yaw = if back.y.abs() >= 1. - f32::EPSILON {
            (-right.z).atan2(right.x)
        } else {
            back.x.atan2(back.z)
        };
        let limit = std::f32::consts::FRAC_PI_2 - f32::EPSILON;
        camera.pitch = (-back.y).clamp(-1., 1.).asin().clamp(-limit, limit);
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
        response: &egui::Response,
        distance: f32,
    ) {
        let s = &*STYLE;
        let area = area(viewport);
        let center = cube_center(area);
        let clicked = response.clicked();
        let (pointer, now) = ui.input(|i| {
            (
                i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()),
                i.time,
            )
        });
        let hover = pointer.filter(|p| response.hovered() && response.rect.contains(*p));
        let rotation = Mat3::from_mat4(camera.view());
        for (i, axis) in Vec3::AXES.into_iter().enumerate() {
            let mid = Vec3::from_array(s.axis_mid[i]) / s.axis_unit;
            let half = axis * s.axis_half / s.axis_unit;
            let point = |v: Vec3| {
                let v = rotation * v;
                center + egui::vec2(v.x, -v.y) * s.half_edge
            };
            let color = rgb([s.x, s.y, s.z][i]);
            let end = point(mid + half);
            painter.line_segment([point(mid - half), end], Stroke::new(s.axis_stroke, color));
            painter.text(
                end,
                Align2::CENTER_CENTER,
                &s.axes[i],
                FontId::proportional(s.axis_font_size),
                color,
            );
        }
        self.model.get_or_init(|| embedded::Model::load(ui));
        let over = if let Some(Some(model)) = self.model.get_mut() {
            model.draw(painter, camera, center, hover)
        } else {
            fallback::draw(ui, painter, camera, area, hover)
        };
        let mut target = over.map(|f| FACES[f].0);
        if camera.forward().abs().max_element() > s.arrow_threshold {
            let hit_size = arrow_size(ui.input(|i| i.has_touch_screen()));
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
                let hovered = hover
                    .is_some_and(|p| Rect::from_center_size(at, Vec2::splat(hit_size)).contains(p));
                if hovered {
                    target = Some(cardinal(normal));
                }
                let base = at - offset * s.arrow_size;
                painter.add(Shape::convex_polygon(
                    vec![
                        at + offset * s.arrow_tip,
                        base + side * s.arrow_size,
                        base - side * s.arrow_size,
                    ],
                    rgb(if hovered { s.arrow_hover } else { s.arrow }),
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
mod tests;

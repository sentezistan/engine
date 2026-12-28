//! Project world-sized joint handles into the editor overlay.
use super::{Markers, View};
use crate::config;
use egui::{Color32, Painter, Shape, Stroke};
use sentez_types::glam::Vec3;

type Tint = (u8, u8, u8, u8);
fn color((r, g, b, a): Tint) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

fn taper(painter: &Painter, view: &View, base: Vec3, tip: Vec3, radius: f32, tint: Tint) {
    let (Some(a), Some(b)) = (view.project(base), view.project(tip)) else {
        return;
    };
    let direction = b - a;
    let width = radius / view.world_per_px(base);
    if direction.length_sq() <= f32::EPSILON {
        painter.circle_filled(a, width, color(tint));
        return;
    }
    let side = egui::vec2(-direction.y, direction.x).normalized() * width;
    painter.add(Shape::convex_polygon(
        vec![a - side, b, a + side],
        color(tint),
        Stroke::NONE,
    ));
}

fn arrow(painter: &Painter, view: &View, origin: Vec3, axis: Vec3, tint: Tint) {
    let g = &config::gizmo().joints;
    let unit = axis * g.radius;
    let tail = origin + unit * g.arrow_start;
    let tip = origin + unit * g.arrow_end;
    let neck = tip - unit * g.head_length;
    if let (Some(a), Some(b)) = (view.project(tail), view.project(neck)) {
        let width = 2. * g.shaft_width * g.radius / view.world_per_px(neck);
        painter.line_segment([a, b], Stroke::new(width, color(tint)));
    }
    taper(painter, view, neck, tip, g.head_width * g.radius, tint);
}

impl Markers {
    pub fn paint(&self, painter: &Painter, view: &View) {
        let g = &config::gizmo().joints;
        let mut sorted: Vec<_> = self.visible.iter().collect();
        sorted.sort_unstable_by(|a, b| {
            let depth = |m: &super::Marker| {
                (m.frame.position.to_glam() - view.camera.eye).dot(view.camera.forward())
            };
            depth(b).total_cmp(&depth(a))
        });
        for m in sorted {
            let start = m.frame.position.to_glam();
            let Some(p) = view.project(start) else {
                continue;
            };
            let (radius, tint) = if !m.bone {
                (g.radius, g.attachment)
            } else if m.selected {
                (g.selected_radius, g.selected_joint)
            } else {
                (g.joint_radius, g.joint)
            };
            let body = if m.selected { g.selected_bone } else { g.bone };
            for &end in &m.children {
                let delta = end - start;
                let length = delta.length();
                if length <= f32::EPSILON {
                    continue;
                }
                let collar =
                    start + delta / length * (g.collar_offset * length).min(g.collar_limit);
                let width = (length * g.collar_width).clamp(g.collar_min, g.collar_max);
                taper(painter, view, collar, start, width, body);
                taper(painter, view, collar, end, width, body);
            }
            if m.axes {
                arrow(painter, view, start, m.frame.rotation.x_axis, g.primary);
                arrow(painter, view, start, m.frame.rotation.y_axis, g.secondary);
            }
            painter.circle_filled(p, radius / view.world_per_px(start), color(tint));
        }
    }
}

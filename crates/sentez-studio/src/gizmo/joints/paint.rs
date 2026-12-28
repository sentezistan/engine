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
    let g = &config::gizmo().joints;
    let Some(direction) = (tip - base).try_normalize() else {
        return;
    };
    let u = direction.any_orthonormal_vector();
    let v = direction.cross(u);
    let ring = |i: usize| {
        let (sin, cos) = (std::f32::consts::TAU * i as f32 / g.segments as f32).sin_cos();
        u * cos + v * sin
    };
    let Some(apex) = view.project(tip) else {
        return;
    };
    let mut mesh = egui::Mesh::default();
    let light = -view.camera.forward();
    let slope = radius / (tip - base).length();
    for i in 0..g.segments {
        let a = ring(i);
        let b = ring(i + 1);
        let n = ((a + b) / 2. + direction * slope).normalize();
        if n.dot(light) <= 0. {
            continue;
        }
        let (Some(left), Some(right)) = (
            view.project(base + a * radius),
            view.project(base + b * radius),
        ) else {
            continue;
        };
        let shade = g.ambient + (1. - g.ambient) * n.dot(light);
        let tint = color(tint).gamma_multiply(shade);
        let first = mesh.vertices.len() as u32;
        for p in [left, right, apex] {
            mesh.colored_vertex(p, tint);
        }
        mesh.add_triangle(first, first + 1, first + 2);
    }
    if mesh.indices.is_empty() {
        if let Some(p) = view.project(base) {
            painter.circle_filled(p, radius / view.world_per_px(base), color(tint));
        }
    } else {
        painter.add(Shape::mesh(mesh));
    }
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
        let mut sorted: Vec<_> = self
            .visible
            .iter()
            .filter(|m| !self.hidden.contains(&m.id))
            .collect();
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
            if m.link {
                if let Some(end) = view.project(m.children[0]) {
                    let tint = if m.selected {
                        g.selected_bone
                    } else if m.enabled {
                        g.link
                    } else {
                        g.disabled_link
                    };
                    painter.line_segment([p, end], Stroke::new(g.link_width, color(tint)));
                }
                continue;
            }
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

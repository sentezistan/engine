use super::frame::{frame, Frame, PartXf};
use super::settings::{Pivot, Tool};
use super::view::View;
use crate::config;
use egui::Pos2;
use sentez_types::glam::Vec3;

/// One grabbable piece of a gizmo: a tool, an axis (0..3) and the end of the axis (±1).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Handle {
    pub tool: Tool,
    pub axis: usize,
    pub sign: f32,
}

/// Screen-space polyline of a handle: two points for arrows, a ring outline for rotation.
pub struct HandleShape {
    pub handle: Handle,
    pub points: Vec<Pos2>,
    depth: f32,
    center: Option<Pos2>,
}

pub fn build(parts: &[PartXf], pivot: Pivot, tool: Tool, view: &View) -> Vec<HandleShape> {
    let mut out = Vec::new();
    for &t in tool.handle_tools() {
        if t == Tool::Scale
            && parts
                .iter()
                .all(|p| p.size == sentez_types::glam::Vec3::ZERO)
        {
            continue;
        }
        let Some(f) = frame(parts, pivot, t) else {
            continue;
        };
        let wpp = view.world_per_px(f.origin);
        for axis in 0..3 {
            match t {
                Tool::Move | Tool::Scale => arrows(&mut out, &f, t, axis, wpp, view),
                Tool::Rotate => ring(&mut out, &f, axis, wpp, view),
                Tool::None | Tool::Select | Tool::Transform => {}
            }
        }
    }
    out.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    out
}

fn arrows(out: &mut Vec<HandleShape>, f: &Frame, tool: Tool, axis: usize, wpp: f32, view: &View) {
    let g = config::gizmo();
    let (gap, len) = if tool == Tool::Move {
        (
            g.move_tool.gap_px,
            g.move_tool.arrow_px * crate::config::viewport_metrics().arrow_scale,
        )
    } else {
        (g.scale.gap_px, g.scale.handle_px)
    };
    let dir = f.axes.col(axis);
    for sign in [1.0f32, -1.0] {
        let offset = if tool == Tool::Scale {
            f.half[axis]
        } else {
            0.
        };
        let base = f.origin + dir * sign * (offset + gap * wpp);
        let tip = base + dir * sign * len * wpp;
        if let (Some(a), Some(b)) = (view.project(base), view.project(tip)) {
            out.push(HandleShape {
                handle: Handle { tool, axis, sign },
                points: vec![a, b],
                depth: (tip - view.camera.eye).dot(view.camera.forward()),
                center: view.project(f.origin),
            });
        }
    }
}

fn ring(out: &mut Vec<HandleShape>, f: &Frame, axis: usize, wpp: f32, view: &View) {
    let g = config::gizmo();
    let radius = g.rotate.ring_px * wpp;
    let (u, v): (Vec3, Vec3) = (f.axes.col((axis + 1) % 3), f.axes.col((axis + 2) % 3));
    let n = g.rotate.segments;
    let points: Vec<Pos2> = (0..=n)
        .filter_map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            view.project(f.origin + (u * a.cos() + v * a.sin()) * radius)
        })
        .collect();
    if points.len() > 2 {
        out.push(HandleShape {
            handle: Handle {
                tool: Tool::Rotate,
                axis,
                sign: 1.0,
            },
            points,
            depth: (f.origin - view.camera.eye).dot(view.camera.forward()),
            center: view.project(f.origin),
        });
    }
}

fn segment_distance(p: Pos2, a: Pos2, b: Pos2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    let t = if len_sq == 0.0 {
        0.0
    } else {
        ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
    };
    (p - (a + ab * t)).length()
}

fn hit(shape: &HandleShape, p: Pos2) -> Option<(bool, f32)> {
    let g = config::gizmo();
    let h = &g.hit;
    let pts = &shape.points;
    if shape.handle.tool != Tool::Scale
        && shape.center.is_some_and(|c| c.distance(p) <= h.center_px)
    {
        return None;
    }
    match shape.handle.tool {
        Tool::Move => {
            let [a, b] = [pts[0], pts[1]];
            let dir = b - a;
            if dir.length() < g.move_tool.line_width || (p - a).dot(dir) < 0. {
                return None;
            }
            let head = segment_distance(p, b, b + dir.normalized() * g.move_tool.head_length);
            let shaft = segment_distance(p, a, b);
            (head < h.distance_px || shaft < h.shaft_px).then_some((
                head < h.direct_head_px || shaft < g.move_tool.line_width,
                head.min(shaft),
            ))
        }
        Tool::Scale => {
            let raw = pts[1].distance(p);
            let d = raw - g.scale.ball_hit_slack;
            (d < h.distance_px).then_some((raw <= h.direct_ball_px, d))
        }
        Tool::Rotate => {
            let d = pts
                .windows(2)
                .map(|w| segment_distance(p, w[0], w[1]))
                .fold(f32::INFINITY, f32::min);
            (d < h.distance_px).then_some((d <= h.direct_ring_px, d))
        }
        _ => None,
    }
}

pub fn handle_at(shapes: &[HandleShape], p: Pos2) -> Option<Handle> {
    let mut nearest = None;
    let mut distance = f32::INFINITY;
    for shape in shapes.iter().rev() {
        if let Some((direct, d)) = hit(shape, p) {
            if direct {
                return Some(shape.handle);
            }
            if d < distance {
                distance = d;
                nearest = Some(shape.handle);
            }
        }
    }
    nearest
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Rect};
    use sentez_render::camera::Camera;
    use sentez_types::glam::Mat3;

    fn part() -> PartXf {
        PartXf {
            position: Vec3::ZERO,
            rotation: Mat3::IDENTITY,
            size: Vec3::splat(4.0),
        }
    }

    fn view(cam: &Camera) -> View<'_> {
        View {
            camera: cam,
            rect: Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(800.0, 600.0)),
        }
    }

    fn camera() -> Camera {
        Camera {
            eye: Vec3::new(0.0, 0.0, 30.0),
            yaw: 0.0,
            pitch: 0.0,
            ..Camera::default()
        }
    }

    #[test]
    fn move_has_two_arrows_per_axis_and_rotate_one_ring() {
        let cam = camera();
        let v = view(&cam);
        let moves = build(&[part()], Pivot::World, Tool::Move, &v);
        assert_eq!(moves.len(), 6);
        let rings = build(&[part()], Pivot::World, Tool::Rotate, &v);
        assert_eq!(rings.len(), 3);
        let all = build(&[part()], Pivot::World, Tool::Transform, &v);
        assert_eq!(all.len(), 6 + 6 + 3);
        assert!(build(&[part()], Pivot::World, Tool::Select, &v).is_empty());
    }

    #[test]
    fn hit_includes_tip_but_not_end_on_axis() {
        let mut cam = camera();
        cam.fov_degrees = 35.;
        let v = view(&cam);
        let shapes = build(&[part()], Pivot::World, Tool::Move, &v);
        let arrow = shapes.iter().find(|s| s.handle.axis == 0).unwrap();
        assert!((arrow.points[0].distance(v.rect.center()) - 34.).abs() < 0.01);
        assert!(shapes.windows(2).all(|w| w[0].depth >= w[1].depth));
        assert_eq!(
            handle_at(
                &build(&[part()], Pivot::World, Tool::Rotate, &v),
                v.rect.center()
            ),
            None
        );
        let dir = arrow.points[1] - arrow.points[0];
        let expected = config::gizmo().move_tool.arrow_px * config::viewport_metrics().arrow_scale;
        assert!((dir.length() - expected).abs() < 0.01);
        let tip = arrow.points[1] + dir.normalized() * config::gizmo().move_tool.head_length;
        assert_eq!(handle_at(&shapes, tip), Some(arrow.handle));
        assert!(handle_at(&shapes, v.rect.center()).is_none());
    }

    #[test]
    fn nearest_handle_wins_the_hit_test() {
        let cam = camera();
        let v = view(&cam);
        let shapes = build(&[part()], Pivot::World, Tool::Move, &v);
        let x_arrow = shapes
            .iter()
            .find(|s| s.handle.axis == 0 && s.handle.sign > 0.0)
            .unwrap();
        let mid = x_arrow.points[0].lerp(x_arrow.points[1], 0.5);
        let hit = handle_at(&shapes, mid).unwrap();
        assert_eq!((hit.axis, hit.sign), (0, 1.0));
        assert!(handle_at(&shapes, pos2(5.0, 5.0)).is_none());
    }
}

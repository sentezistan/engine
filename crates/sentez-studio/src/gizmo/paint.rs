use super::drag::Drag;
use super::handles::{Handle, HandleShape};
use super::settings::Tool;
use super::view::View;
use crate::config;
use crate::ui::rgb;
use egui::{Color32, FontId, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2};
use sentez_types::glam::Mat3;

fn color(handle: &Handle, active: bool) -> Color32 {
    let c = &config::gizmo().colors;
    rgb(if active { c.hover } else { c.axis(handle.axis) })
}

fn arrow(painter: &Painter, pts: &[Pos2], c: Color32) {
    let g = &config::gizmo().move_tool;
    if pts[0].distance(pts[1]) < g.line_width {
        return;
    }
    painter.line_segment([pts[0], pts[1]], Stroke::new(g.line_width, c));
    let d = (pts[1] - pts[0]).normalized();
    let n = Vec2::new(-d.y, d.x);
    painter.add(Shape::convex_polygon(
        vec![
            pts[1] + d * g.head_length,
            pts[1] + n * g.head_half_width,
            pts[1] - n * g.head_half_width,
        ],
        c,
        Stroke::NONE,
    ));
}

/// Swept sector, start and current spokes and snap ticks of an active rotation.
fn protractor(painter: &Painter, view: &View, d: &Drag, step: Option<f32>, c: Color32) {
    let g = config::gizmo();
    let style = &g.rotate;
    let axis = d.frame.axes.col(d.handle.axis);
    let radius = style.ring_px * view.world_per_px(d.frame.origin);
    let at = |degrees: f32, scale: f32| {
        let dir = Mat3::from_axis_angle(axis, degrees.to_radians()) * d.grab;
        view.project(d.frame.origin + dir * radius * scale)
    };
    let Some(center) = view.project(d.frame.origin) else {
        return;
    };
    let turn = std::f32::consts::TAU.to_degrees();
    let sweep = d.amount.clamp(-turn, turn);
    let steps = (sweep.abs() / turn * style.segments as f32).ceil() as usize;
    let rim: Vec<Pos2> = (0..=steps)
        .filter_map(|i| at(sweep * i as f32 / steps.max(1) as f32, 1.0))
        .collect();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, c.gamma_multiply(style.sector_alpha));
    for p in &rim {
        mesh.colored_vertex(*p, c.gamma_multiply(style.sector_alpha));
    }
    for i in 1..rim.len() as u32 {
        mesh.add_triangle(0, i, i + 1);
    }
    painter.add(Shape::mesh(mesh));
    if let Some(step) = step.filter(|s| turn / s <= style.segments as f32) {
        let mut angle = 0.0;
        while angle < turn {
            if let (Some(a), Some(b)) = (at(angle, style.tick_inner), at(angle, 1.0)) {
                painter.line_segment([a, b], Stroke::new(style.spoke_width, c));
            }
            angle += step;
        }
    }
    for (degrees, color) in [(0.0, rgb(g.colors.guide)), (d.amount, c)] {
        if let Some(end) = at(degrees, 1.0) {
            painter.line_segment([center, end], Stroke::new(style.spoke_width, color));
        }
    }
}

fn readout(painter: &Painter, tip: Pos2, amount: f32, unit: &str) {
    let r = &config::gizmo().readout;
    let c = &config::gizmo().colors;
    let text = format!(
        "{}{unit}",
        (amount * crate::config::viewport_metrics().readout_precision).round()
            / crate::config::viewport_metrics().readout_precision
    );
    let galley = painter.layout_no_wrap(text, FontId::proportional(r.font_px), rgb(c.readout_text));
    let center = tip + Vec2::new(r.offset[0], r.offset[1]);
    let rect = Rect::from_center_size(
        center,
        galley.size() + Vec2::new(r.padding[0], r.padding[1]),
    );
    painter.rect_filled(rect, r.rounding, rgb(c.readout_fill));
    painter.rect_stroke(
        rect,
        r.rounding,
        Stroke::new(1.0_f32, rgb(c.readout_stroke)),
    );
    painter.galley(
        rect.center() - galley.size() / 2.0,
        galley,
        rgb(c.readout_text),
    );
}

/// Draws handles, the move guide and readout while dragging, and the pivot marker.
pub fn paint(
    painter: &Painter,
    view: &View,
    shapes: &[HandleShape],
    hover: Option<Handle>,
    drag: Option<&Drag>,
    pivot: Option<Pos2>,
    tick_step: Option<f32>,
) {
    let g = config::gizmo();
    let painter = painter.with_clip_rect(view.rect);
    let moving = drag.filter(|d| d.handle.tool == Tool::Move);
    if let Some(d) = moving {
        let axis = d.frame.axes.col(d.handle.axis);
        if let (Some(a), Some(b)) = (
            view.project(d.frame.origin - axis * crate::config::viewport_metrics().guide_length),
            view.project(d.frame.origin + axis * crate::config::viewport_metrics().guide_length),
        ) {
            painter.line_segment([a, b], Stroke::new(1.0_f32, rgb(g.colors.guide)));
        }
    }
    let rotating = drag.filter(|d| d.handle.tool == Tool::Rotate);
    if let Some(d) = rotating {
        let held = color(&d.handle, true);
        protractor(&painter, view, d, tick_step, held);
    }
    for shape in shapes {
        let h = shape.handle;
        if moving.or(rotating).is_some_and(|d| d.handle != h) {
            continue;
        }
        let c = color(&h, hover == Some(h) && drag.is_none());
        let pts = &shape.points;
        match h.tool {
            Tool::Move => arrow(&painter, pts, c),
            Tool::Scale => {
                painter.line_segment([pts[0], pts[1]], Stroke::new(g.scale.line_width, c));
                painter.circle_filled(pts[1], g.scale.ball_radius, c);
            }
            Tool::Rotate => {
                let hot = hover == Some(h) && drag.is_none();
                let w = if hot {
                    g.rotate.width_hover
                } else {
                    g.rotate.width
                };
                painter.add(Shape::line(pts.clone(), Stroke::new(w, c)));
            }
            Tool::None | Tool::Select | Tool::Transform => {}
        }
    }
    if let (Some(d), Some(shape)) = (
        moving,
        shapes
            .iter()
            .find(|s| moving.is_some_and(|d| d.handle == s.handle)),
    ) {
        if let Some(tip) = shape.points.last() {
            readout(
                &painter,
                *tip,
                crate::units::meters(d.amount),
                &config::ribbon().snap.move_suffix,
            );
        }
    }
    if let Some(d) = rotating {
        let axis = d.frame.axes.col(d.handle.axis);
        let end = Mat3::from_axis_angle(axis, d.amount.to_radians()) * d.grab;
        let radius = g.rotate.ring_px * view.world_per_px(d.frame.origin);
        if let Some(tip) = view.project(d.frame.origin + end * radius) {
            readout(&painter, tip, d.amount, &g.rotate.unit);
        }
    }
    if let Some(c) = pivot {
        painter.circle_filled(c, g.pivot.ring_radius, rgb(g.colors.pivot_ring));
        painter.circle_filled(c, g.pivot.dot_radius, rgb(g.colors.pivot_dot));
    }
}
#[test]
fn move_arrow_has_one_solid_shaft_and_an_unoutlined_head() {
    let ctx = egui::Context::default();
    let c = rgb(config::gizmo().colors.axis_x);
    let output = ctx.run(Default::default(), |ctx| {
        let painter = ctx.debug_painter();
        arrow(&painter, &[egui::pos2(10., 50.), egui::pos2(100., 50.)], c);
    });
    let strokes: Vec<_> = output
        .shapes
        .iter()
        .filter_map(|s| match &s.shape {
            Shape::LineSegment { stroke, .. } => Some(stroke),
            _ => None,
        })
        .collect();
    assert_eq!(strokes.len(), 1);
    assert_eq!(strokes[0].width, 6.);
    assert_eq!(strokes[0].color, egui::epaint::ColorMode::Solid(c));
    assert!(output.shapes.iter().any(|s| matches!(&s.shape, Shape::Path(path) if path.stroke.is_empty() && path.fill == c && path.points[0] == egui::pos2(124.,50.))));
}

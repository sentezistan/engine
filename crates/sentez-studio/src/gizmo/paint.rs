use super::drag::Drag;
use super::handles::{Handle, HandleShape};
use super::settings::Tool;
use super::view::View;
use crate::config;
use crate::ui::rgb;
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Vec2};

fn color(handle: &Handle, active: bool) -> Color32 {
    let c = &config::gizmo().colors;
    rgb(if active { c.hover } else { c.axis(handle.axis) })
}

fn border() -> Stroke {
    let g = config::gizmo();
    Stroke::new(g.outline_px, rgb(g.colors.outline))
}

fn shaft(painter: &Painter, pts: &[Pos2], stroke: Stroke) {
    let edge = border();
    painter.line_segment(
        [pts[0], pts[1]],
        Stroke::new(stroke.width + edge.width * 2., edge.color),
    );
    painter.line_segment([pts[0], pts[1]], stroke);
}

fn arrow(painter: &Painter, pts: &[Pos2], c: Color32) {
    let g = &config::gizmo().move_tool;
    if pts[0].distance(pts[1]) < g.line_width {
        return;
    }
    shaft(painter, pts, Stroke::new(g.line_width, c));
    let d = (pts[1] - pts[0]).normalized();
    let n = Vec2::new(-d.y, d.x);
    painter.add(Shape::convex_polygon(
        vec![
            pts[1] + d * g.head_length,
            pts[1] + n * g.head_half_width,
            pts[1] - n * g.head_half_width,
        ],
        c,
        border(),
    ));
}

fn readout(painter: &Painter, tip: Pos2, amount: f32) {
    let r = &config::gizmo().readout;
    let c = &config::gizmo().colors;
    let text = format!(
        "{}",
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
    for shape in shapes {
        let h = shape.handle;
        if moving.is_some_and(|d| d.handle != h) {
            continue;
        }
        let c = color(&h, hover == Some(h) && drag.is_none());
        let pts = &shape.points;
        match h.tool {
            Tool::Move => arrow(&painter, pts, c),
            Tool::Scale => {
                shaft(&painter, pts, Stroke::new(g.scale.line_width, c));
                painter.circle(pts[1], g.scale.ball_radius, c, border());
            }
            Tool::Rotate => {
                let hot = hover == Some(h) && drag.is_none();
                let w = if hot {
                    g.rotate.width_hover
                } else {
                    g.rotate.width
                };
                let edge = border();
                painter.add(Shape::line(
                    pts.clone(),
                    Stroke::new(w + edge.width * 2., edge.color),
                ));
                painter.add(Shape::line(pts.clone(), Stroke::new(w, c)));
            }
            Tool::Select | Tool::Transform => {}
        }
    }
    if let (Some(d), Some(shape)) = (
        moving,
        shapes
            .iter()
            .find(|s| moving.is_some_and(|d| d.handle == s.handle)),
    ) {
        if let Some(tip) = shape.points.last() {
            readout(&painter, *tip, d.amount);
        }
    }
    if let Some(c) = pivot {
        painter.circle_filled(c, g.pivot.ring_radius, rgb(g.colors.pivot_ring));
        painter.circle_filled(c, g.pivot.dot_radius, rgb(g.colors.pivot_dot));
    }
}

#[test]
fn move_arrow_keeps_contrast_on_axis_colored_background() {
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
    assert_eq!(strokes.len(), 2);
    assert_eq!(strokes[1].color, egui::epaint::ColorMode::Solid(c));
    assert_ne!(strokes[0].color, egui::epaint::ColorMode::Solid(c));
    assert!(strokes[0].width > strokes[1].width);
}

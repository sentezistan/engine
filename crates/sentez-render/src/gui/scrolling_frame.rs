//! `ScrollingFrame` scroll bars.

use super::*;

pub(super) fn scroll_bars(
    painter: &Painter,
    dm: &DataModel,
    e: &Element,
    bounds: Rect,
    group: Tint,
) {
    let Some(scroll) = e.scroll else {
        return;
    };
    let thickness = dm
        .property(e.id, names::ScrollBarThickness)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    let tint = group.apply(color(
        dm,
        e.id,
        names::ScrollBarImageColor3,
        names::ScrollBarImageTransparency,
    ));
    if tint.a() == 0 || thickness <= 0. {
        return;
    }
    let canvas = egui::vec2(scroll.canvas.x, scroll.canvas.y);
    let at = egui::vec2(scroll.position.x, scroll.position.y);
    let window = egui::vec2(scroll.window.x, scroll.window.y);
    let shown = window / canvas.max(egui::Vec2::splat(1.));
    if scroll.room.y > 0. {
        let min = egui::pos2(bounds.right() - thickness, bounds.top() + at.y * shown.y);
        let size = egui::vec2(thickness, window.y * shown.y);
        painter.rect_filled(Rect::from_min_size(min, size), thickness / 2., tint);
    }
    if scroll.room.x > 0. {
        let min = egui::pos2(bounds.left() + at.x * shown.x, bounds.bottom() - thickness);
        let size = egui::vec2(window.x * shown.x, thickness);
        painter.rect_filled(Rect::from_min_size(min, size), thickness / 2., tint);
    }
}

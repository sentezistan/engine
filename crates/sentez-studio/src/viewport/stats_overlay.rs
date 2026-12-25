//! Translucent text block in the viewport corner listing the frame measurements.

use crate::perf::Perf;
use egui::{Color32, FontId, Painter, Rect, Vec2};

pub fn paint(painter: &Painter, rect: Rect, perf: &Perf) {
    let font = FontId::monospace(crate::config::viewport_metrics().stats_font);
    let lines = perf.lines();
    let max_width = (rect.width() - crate::config::viewport_metrics().stats_reserved_width).max(1.);
    let galleys: Vec<_> = lines
        .iter()
        .map(|l| {
            let color = if l.warn {
                crate::ui::rgb(crate::config::viewport_metrics().warning_rgb)
            } else {
                Color32::from_gray(crate::config::viewport_metrics().stats_gray)
            };
            painter.layout(l.text.clone(), font.clone(), color, max_width)
        })
        .collect();
    let width = galleys.iter().map(|g| g.size().x).fold(0.0, f32::max)
        + crate::config::viewport_metrics().stats_padding_width;
    let height = galleys.iter().map(|g| g.size().y).sum::<f32>()
        + crate::config::viewport_metrics().stats_padding_height;
    let panel = Rect::from_min_size(
        egui::pos2(
            rect.right() - width - crate::config::viewport_metrics().stats_margin,
            rect.top() + crate::config::viewport_metrics().stats_margin,
        ),
        Vec2::new(width, height),
    );
    painter.rect_filled(
        panel,
        crate::config::viewport_metrics().stats_radius,
        Color32::from_black_alpha(crate::config::viewport_metrics().stats_alpha),
    );
    let mut pos = panel.left_top()
        + Vec2::new(
            crate::config::viewport_metrics().stats_text_x,
            crate::config::viewport_metrics().stats_text_y,
        );
    for galley in galleys {
        let h = galley.size().y;
        painter.galley(pos, galley, Color32::WHITE);
        pos.y += h;
    }
}

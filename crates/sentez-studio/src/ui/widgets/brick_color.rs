use super::dropdown;
use crate::config;
use crate::ui::rgb;
use egui::{Id, Rect, Stroke, Ui, Vec2};
use std::sync::LazyLock;

pub fn brick_color_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    current: i64,
    mixed: bool,
    enabled: bool,
) -> Option<i64> {
    let palette = sentez_dom::brick_palette();
    static LABELS: LazyLock<Vec<String>> = LazyLock::new(|| {
        sentez_dom::brick_palette()
            .iter()
            .map(|c| format!("{} — {}", c.number, c.name))
            .collect()
    });
    let selected = sentez_dom::brick_color::index_of(current);
    let fallback;
    let shown = if mixed {
        ""
    } else if let Some(index) = selected {
        &LABELS[index]
    } else {
        fallback = current.to_string();
        &fallback
    };
    let side = rect
        .height()
        .min(crate::config::widget_metrics().color_side);
    let swatch = Rect::from_min_size(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().color_inset,
            rect.center().y - side / 2.0,
        ),
        Vec2::splat(side),
    );
    let color = selected.map_or(rgb(config::theme().colors.panel_alt), |i| {
        let (r, g, b) = palette[i].rgb;
        egui::Color32::from_rgb(r, g, b)
    });
    ui.painter().rect_filled(swatch, 1.0, color);
    ui.painter().rect_stroke(
        swatch,
        1.0,
        Stroke::new(1.0_f32, rgb(config::theme().colors.divider)),
    );
    let field = Rect::from_min_max(
        rect.min + egui::vec2(crate::config::widget_metrics().color_field_x, 0.0),
        rect.max,
    );
    dropdown(
        ui,
        id,
        field,
        shown,
        &LABELS,
        selected.filter(|_| !mixed),
        enabled,
    )
    .map(|index| palette[index].number)
}

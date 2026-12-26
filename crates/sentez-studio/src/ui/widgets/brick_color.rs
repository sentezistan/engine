use super::dropdown;
use crate::config;
use crate::ui::rgb;
use egui::{Id, Rect, Stroke, Ui, Vec2};

pub fn brick_color_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    current: i64,
    mixed: bool,
    enabled: bool,
) -> Option<i64> {
    let palette = sentez_dom::brick_palette();
    let selected = palette.iter().position(|c| c.number == current);
    let names: Vec<String> = palette
        .iter()
        .map(|c| format!("{} — {}", c.number, c.name))
        .collect();
    let shown = if mixed {
        String::new()
    } else {
        selected.map_or_else(|| current.to_string(), |i| names[i].clone())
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
        &shown,
        &names,
        selected.filter(|_| !mixed),
        enabled,
    )
    .map(|index| palette[index].number)
}

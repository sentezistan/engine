use super::property_text;
use crate::config;
use crate::ui::rgb;
use egui::{Color32, Id, Rect, Stroke, Ui, Vec2};
use std::sync::LazyLock;

pub fn brick_color_editor(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    current: i64,
    mixed: bool,
    enabled: bool,
    more: &mut bool,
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
    property_text(ui, field, shown, ui.visuals().text_color());
    let response = ui.interact(
        rect,
        id,
        if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        },
    );
    let popup = id.with("palette");
    if enabled && response.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup));
    }
    let mut choice = None;
    egui::popup::popup_below_widget(
        ui,
        popup,
        &response,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            choice = honeycomb(ui, (!mixed).then_some(current));
            *more = ui
                .add_sized(
                    [ui.available_width(), config::widget_metrics().picker_pitch],
                    egui::Button::new(&config::ui_text().color_picker.more),
                )
                .clicked();
            if choice.is_some() || *more {
                ui.memory_mut(|mem| mem.close_popup());
            }
        },
    );
    choice
}

fn rows() -> &'static Vec<Vec<&'static sentez_dom::BrickColorChoice>> {
    static ROWS: LazyLock<Vec<Vec<&sentez_dom::BrickColorChoice>>> = LazyLock::new(|| {
        let metrics = config::widget_metrics();
        let mut chromatic: Vec<_> = sentez_dom::brick_palette()
            .iter()
            .filter(|c| !metrics.picker_neutrals.contains(&c.number))
            .collect();
        chromatic.sort_by(|a, b| {
            let hue = |c: &sentez_dom::BrickColorChoice| {
                let v = c.color();
                egui::ecolor::Hsva::from_rgb([v.r, v.g, v.b]).h
            };
            hue(a).total_cmp(&hue(b))
        });
        let mut colors = chromatic.into_iter();
        let mut rows: Vec<Vec<_>> = metrics
            .picker_rows
            .iter()
            .map(|&width| colors.by_ref().take(width).collect())
            .collect();
        for chunk in colors
            .collect::<Vec<_>>()
            .chunks(metrics.picker_tile_columns)
        {
            rows.push(chunk.to_vec());
        }
        rows.push(
            metrics
                .picker_neutrals
                .iter()
                .filter_map(|&id| sentez_dom::brick_color::by_number(id))
                .collect(),
        );
        rows
    });
    &ROWS
}

fn honeycomb(ui: &mut Ui, current: Option<i64>) -> Option<i64> {
    let metrics = config::widget_metrics();
    let rows = rows();
    let pitch = metrics.picker_pitch;
    let radius = pitch / (std::f32::consts::FRAC_PI_3.sin() * 2.);
    let spacing = pitch * std::f32::consts::FRAC_PI_3.sin();
    let cols = rows.iter().map(Vec::len).max().unwrap_or_default();
    let size = Vec2::new(
        (cols + 1) as f32 * pitch,
        (rows.len() + 1) as f32 * spacing + radius,
    );
    let (area, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let pointer = response.hover_pos();
    let mut choice = None;
    let mut selected = None;
    for (y, row) in rows.iter().enumerate() {
        for (x, color) in row.iter().enumerate() {
            let center = egui::pos2(
                area.center().x + (x as f32 - (row.len() - 1) as f32 / 2.) * pitch,
                area.top()
                    + spacing * (y + 1) as f32
                    + if y + 1 == rows.len() { radius } else { 0. },
            );
            let hover = pointer.is_some_and(|p| {
                let d = (p - center).abs();
                d.x <= pitch / 2. && d.y + d.x / (std::f32::consts::FRAC_PI_3.sin() * 2.) <= radius
            });
            if hover {
                if response.clicked() {
                    choice = Some(color.number);
                }
                response.clone().on_hover_text_at_pointer(&color.name);
            }
            let (r, g, b) = color.rgb;
            let stroke = if hover {
                Stroke::new(2.0_f32, Color32::WHITE)
            } else {
                Stroke::NONE
            };
            ui.painter()
                .add(hex(center, radius - 1., Color32::from_rgb(r, g, b), stroke));
            if Some(color.number) == current {
                selected = Some(center);
            }
        }
    }
    if let Some(center) = selected {
        for (i, ring) in metrics.picker_rings.iter().enumerate() {
            ui.painter().add(hex(
                center,
                radius + 1. - 2. * i as f32,
                Color32::TRANSPARENT,
                Stroke::new(2.0_f32, rgb(*ring)),
            ));
        }
    }
    choice
}

fn hex(center: egui::Pos2, radius: f32, fill: Color32, stroke: Stroke) -> egui::Shape {
    let step = std::f32::consts::FRAC_PI_3;
    let mut angle = -std::f32::consts::FRAC_PI_2;
    let mut points = Vec::new();
    while angle < std::f32::consts::PI + step {
        points.push(center + Vec2::angled(angle) * radius);
        angle += step;
    }
    egui::Shape::convex_polygon(points, fill, stroke)
}

#[test]
fn each_palette_entry_has_one_cell() {
    let mut ids: Vec<_> = rows().iter().flatten().map(|c| c.number).collect();
    let count = sentez_dom::brick_palette().len();
    assert_eq!(ids.len(), count);
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count);
}

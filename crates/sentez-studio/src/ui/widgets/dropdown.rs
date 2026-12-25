use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, Color32, FontId, Id, PopupCloseBehavior, Rect, Sense, Ui, Vec2};

/// A drop-down field in `rect`; returns the index chosen this frame.
pub fn dropdown(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    shown: &str,
    items: &[String],
    selected: Option<usize>,
    enabled: bool,
) -> Option<usize> {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let font = FontId::proportional(m.properties_font_size);
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, id, sense);
    if enabled && resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, rgb(c.hover_bg));
    }
    let ink = if enabled {
        rgb(c.text)
    } else {
        rgb(c.text_dim)
    };
    ui.painter().with_clip_rect(rect).text(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().dropdown_text_x,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        shown,
        font.clone(),
        ink,
    );
    icons::paint(
        ui.painter(),
        Rect::from_center_size(
            egui::pos2(
                rect.max.x - crate::config::widget_metrics().dropdown_arrow_inset,
                rect.center().y,
            ),
            Vec2::splat(crate::config::widget_metrics().dropdown_arrow_size),
        ),
        "chevron-down",
        rgb(c.text_dim),
    );
    let popup = id.with("popup");
    if resp.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(popup));
    }
    let mut chosen = None;
    egui::popup::popup_below_widget(ui, popup, &resp, PopupCloseBehavior::CloseOnClick, |ui| {
        ui.set_min_width(
            rect.width()
                .max(crate::config::widget_metrics().dropdown_min_width),
        );
        egui::ScrollArea::vertical()
            .max_height(crate::config::widget_metrics().dropdown_max_height)
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for (i, name) in items.iter().enumerate() {
                    let (row, r) = ui.allocate_exact_size(
                        Vec2::new(ui.available_width(), m.properties_row_height),
                        Sense::click(),
                    );
                    let fill = if Some(i) == selected {
                        Some(c.select_bg)
                    } else if r.hovered() {
                        Some(c.hover_bg)
                    } else {
                        None
                    };
                    if let Some(f) = fill {
                        ui.painter().rect_filled(row, 0.0, rgb(f));
                    }
                    ui.painter().text(
                        egui::pos2(
                            row.min.x + crate::config::widget_metrics().dropdown_item_x,
                            row.center().y,
                        ),
                        Align2::LEFT_CENTER,
                        name,
                        font.clone(),
                        Color32::from_rgb(c.text[0], c.text[1], c.text[2]),
                    );
                    if r.clicked() {
                        chosen = Some(i);
                    }
                }
            });
    });
    chosen
}

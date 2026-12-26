use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense, Ui, Vec2};

/// A collapsible category bar; returns true when clicked (the caller owns the open state).
pub fn section_header(ui: &mut Ui, label: &str, open: bool) -> bool {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m.category_height),
        Sense::click(),
    );
    let fill = if resp.hovered() {
        c.hover_bg
    } else {
        c.panel_dark
    };
    ui.painter().rect_filled(rect, 0.0, rgb(fill));
    icons::paint(
        ui.painter(),
        egui::Rect::from_center_size(
            egui::pos2(
                rect.min.x + crate::config::widget_metrics().section_arrow_x,
                rect.center().y,
            ),
            Vec2::splat(crate::config::widget_metrics().section_arrow_side),
        ),
        if open {
            "caret-down-filled"
        } else {
            "caret-right-filled"
        },
        rgb(c.text_dim),
    );
    ui.painter().text(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().section_text_x,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(m.properties_font_size),
        rgb(c.text),
    );
    resp.clicked()
}

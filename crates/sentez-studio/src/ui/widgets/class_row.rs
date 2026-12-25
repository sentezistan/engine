use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Response, Sense, Ui, Vec2};

pub fn class_row(ui: &mut Ui, class: &str, icon: &str, color: crate::config::Rgb) -> Response {
    let c = &config::theme().colors;
    let m = &config::theme().metrics;
    let (rect, resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m.explorer_row_height + 2.0),
        Sense::click(),
    );
    if resp.hovered() {
        ui.painter().rect_filled(rect, 2.0, rgb(c.hover_bg));
    }
    let icon_rect = egui::Rect::from_center_size(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().class_icon_x,
            rect.center().y,
        ),
        Vec2::splat(m.explorer_icon_size),
    );
    icons::paint(ui.painter(), icon_rect, icon, rgb(color));
    ui.painter().text(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().class_label_x,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        class,
        FontId::proportional(m.explorer_font_size),
        rgb(c.text),
    );
    resp
}

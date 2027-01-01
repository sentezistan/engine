//! Shared controls for the chat transcript, provider menu and prompt bar.
use crate::{
    config,
    ui::{icons, rgb},
};
use egui::{Align2, FontId, Rect, Response, Sense, Stroke, Ui, Vec2};

pub(crate) fn suggestion(ui: &mut Ui, icon: &str, label: &str) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let width = ui.available_width().min(m.chip_width);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, m.chip_height), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(
        rect,
        m.chip_radius,
        rgb(if response.hovered() {
            c.panel_alt
        } else {
            c.panel_dark
        }),
    );
    painter.rect_stroke(rect, m.chip_radius, Stroke::new(1_f32, rgb(c.divider)));
    let center = rect.left_center() + Vec2::X * (m.chip_height / 2.);
    icons::paint(
        &painter,
        Rect::from_center_size(center, Vec2::splat(m.icon_size)),
        icon,
        rgb(c.text_dim),
    );
    painter.text(
        rect.left_center() + Vec2::X * (m.content_margin * 2.),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(m.chip_font),
        rgb(c.text),
    );
    response.on_hover_text(label)
}

pub(crate) fn circle(ui: &mut Ui, icon: &str, tip: &str, primary: bool) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(m.action_height), Sense::click());
    let background = if primary && ui.is_enabled() {
        c.accent
    } else if response.hovered() {
        c.hover_bg
    } else {
        c.panel_alt
    };
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2., rgb(background));
    let tint = if !ui.is_enabled() {
        c.faint
    } else if primary {
        c.selection_text
    } else {
        c.text
    };
    icons::paint(
        ui.painter(),
        Rect::from_center_size(rect.center(), Vec2::splat(m.icon_size)),
        icon,
        rgb(tint),
    );
    response.on_hover_text(tip)
}

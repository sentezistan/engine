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
        c.text_dim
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
pub(crate) fn picker(ui: &mut Ui, title: &str, limit: f32, pill: bool) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let mut job = egui::text::LayoutJob::simple_singleline(
        title.to_owned(),
        FontId::proportional(m.greeting_font),
        rgb(c.text),
    );
    job.wrap.max_width = (limit - m.action_height).max(1.);
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let galley = ui.fonts(|f| f.layout_job(job));
    let size = egui::vec2(
        (galley.size().x + m.action_height).min(limit.max(1.)),
        m.action_height,
    );
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let painter = ui.painter_at(rect);
    if response.hovered() || pill {
        painter.rect_filled(
            rect,
            if pill {
                m.action_height / 2.
            } else {
                m.corner / 2.
            },
            rgb(if response.hovered() {
                c.hover_bg
            } else {
                c.panel_alt
            }),
        );
    }
    painter.galley(
        rect.left_center() + egui::vec2(m.corner / 2., -galley.size().y / 2.),
        galley,
        rgb(c.text),
    );
    icons::paint(
        &painter,
        Rect::from_center_size(
            rect.right_center() - Vec2::X * m.inset,
            Vec2::splat(m.message_size),
        ),
        "chevron-down",
        rgb(c.text_dim),
    );
    response.on_hover_text(title)
}
pub(crate) fn menu(ui: &mut Ui, title: &str, limit: f32, body: impl FnOnce(&mut Ui)) -> Response {
    let response = picker(ui, title, limit, false);
    let id = response.id.with("picker");
    if response.clicked() {
        ui.memory_mut(|mem| mem.toggle_popup(id));
    }
    let side = if response.rect.center().y > ui.ctx().screen_rect().center().y {
        egui::AboveOrBelow::Above
    } else {
        egui::AboveOrBelow::Below
    };
    egui::popup::popup_above_or_below_widget(
        ui,
        id,
        &response,
        side,
        egui::PopupCloseBehavior::CloseOnClickOutside,
        body,
    );
    response
}
pub(crate) fn status(ui: &mut Ui, ready: bool) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(m.icon_size), Sense::hover());
    ui.painter().circle_filled(
        rect.center(),
        m.inset / 2.,
        rgb(if ready { c.accent } else { c.text_dim }),
    );
    response
}
pub(crate) fn mark(ui: &mut Ui) {
    let (rect, _) =
        ui.allocate_exact_size(Vec2::splat(config::assistant().icon_size), Sense::hover());
    icons::paint(
        ui.painter(),
        rect,
        "sparkles",
        rgb(config::theme().colors.accent),
    );
}
pub(crate) fn field(ui: &mut Ui, value: &mut String, hint: &str, password: bool) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let width = ui.available_width().max(1.);
    let frame = egui::Frame::none()
        .fill(rgb(c.bg))
        .inner_margin(egui::Margin::symmetric(m.chip_radius, m.field_gap))
        .rounding(m.field_gap);
    let response = frame.show(ui, |ui| {
        ui.set_width((width - 2. * m.chip_radius).max(1.));
        ui.visuals_mut().override_text_color = None;
        let field = egui::TextEdit::singleline(value)
            .frame(false)
            .margin(Vec2::ZERO)
            .password(password)
            .font(FontId::proportional(m.chip_font))
            .text_color(rgb(c.text))
            .hint_text(
                egui::RichText::new(hint)
                    .color(rgb(c.text_dim))
                    .size(m.chip_font),
            )
            .desired_width(ui.available_width());
        ui.add(field)
    });
    let edit = response.inner;
    let stroke = if edit.has_focus() {
        c.accent
    } else if response.response.hovered() {
        c.text_dim
    } else {
        c.divider
    };
    ui.painter().rect_stroke(
        response.response.rect,
        m.field_gap,
        Stroke::new(1_f32, rgb(stroke)),
    );
    if response.response.clicked() {
        edit.request_focus();
    }
    edit
}

pub(crate) fn pill(ui: &mut Ui, label: &str, primary: bool) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    let text = egui::RichText::new(label)
        .size(m.chip_font)
        .color(rgb(if primary { c.selection_text } else { c.text }));
    ui.scope(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(m.inset, m.gap);
        ui.add(
            egui::Button::new(text)
                .rounding(m.corner)
                .stroke(Stroke::NONE)
                .fill(rgb(if primary { c.accent } else { c.panel_alt }))
                .wrap_mode(egui::TextWrapMode::Extend),
        )
    })
    .inner
}
pub(crate) fn text_action(ui: &mut Ui, label: &str) -> Response {
    let m = config::assistant();
    let c = &config::theme().colors;
    ui.add(
        egui::Button::new(
            egui::RichText::new(label)
                .size(m.caption_font)
                .color(rgb(c.text_dim)),
        )
        .frame(false),
    )
}

use crate::config;
use crate::ui::{icons, rgb};
use egui::{vec2, Align2, FontId, Rect, Response, Sense, Ui};

pub fn sidebar_item(
    ui: &mut Ui,
    icon: &str,
    label: &str,
    compact: bool,
    active: bool,
    primary: bool,
) -> Response {
    let h = config::home();
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), h.nav_height), Sense::click());
    let hot = response.hovered() || response.has_focus();
    let painter = ui.painter();
    if primary || active || hot {
        let fill = if primary { rgb(h.accent) } else { rgb(h.hover) };
        painter.rect_filled(
            rect,
            h.small,
            if hot {
                fill.gamma_multiply(h.hover_gain)
            } else {
                fill
            },
        );
    }
    let color = rgb(if primary {
        h.ink
    } else if active || hot {
        h.title_color
    } else {
        h.muted
    });
    let center = if compact {
        rect.center()
    } else {
        rect.left_center() + vec2(h.section_gap, 0.)
    };
    icons::paint(
        painter,
        Rect::from_center_size(center, vec2(h.nav_icon, h.nav_icon)),
        icon,
        color,
    );
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    if compact {
        response.on_hover_text(label)
    } else {
        painter.text(
            center + vec2(h.section_gap, 0.),
            Align2::LEFT_CENTER,
            label,
            FontId::proportional(h.body),
            color,
        );
        response
    }
}

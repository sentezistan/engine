use crate::config;
use crate::ui::{icons, rgb};
use egui::{vec2, Align2, FontId, Rect, Response, Sense, Stroke, TextureHandle, Ui};

/// Saved scenes and built-in templates use the same preview and selection treatment.
pub fn project_card(
    ui: &mut Ui,
    width: f32,
    name: &str,
    image: Option<&TextureHandle>,
    selected: bool,
    loading: bool,
) -> Response {
    let h = config::home();
    let (rect, response) =
        ui.allocate_exact_size(vec2(width, width * h.aspect + h.footer), Sense::click());
    if !ui.is_rect_visible(rect) {
        return response;
    }
    let painter = ui.painter();
    let hot = response.hovered() || response.has_focus();
    painter.rect_filled(rect, h.radius, rgb(if hot { h.hover } else { h.surface }));
    let preview = Rect::from_min_size(
        rect.min + vec2(h.small, h.small),
        vec2(width - h.small * 2., (width - h.small * 2.) * h.aspect),
    );
    if let Some(tex) = image {
        crate::ui::retain_texture(ui.ctx(), tex);
        egui::Image::new(tex)
            .rounding(h.thumb_radius)
            .paint_at(ui, preview);
    } else if loading {
        egui::Spinner::new().paint_at(
            ui,
            Rect::from_center_size(preview.center(), vec2(h.badge, h.badge)),
        );
    } else {
        painter.text(
            preview.center(),
            Align2::CENTER_CENTER,
            &h.no_preview,
            FontId::proportional(h.small_text),
            rgb(h.muted),
        );
    }
    let color = h.title_color;
    let label = painter.with_clip_rect(rect.shrink(h.small).intersect(ui.clip_rect()));
    label.text(
        egui::pos2(rect.left() + h.gap, (preview.bottom() + rect.bottom()) / 2.),
        Align2::LEFT_CENTER,
        name,
        FontId::proportional(h.body),
        rgb(color),
    );
    let edge = if selected || hot { h.accent } else { h.line };
    painter.rect_stroke(
        rect,
        h.radius,
        Stroke::new(
            if selected {
                h.selected_stroke
            } else {
                h.card_stroke
            },
            rgb(edge),
        ),
    );
    if selected {
        let center = rect.right_top() + vec2(-h.gap, h.gap) + vec2(-h.small, h.small);
        painter.circle_filled(center, h.badge / 2., rgb(h.accent));
        icons::paint(
            painter,
            Rect::from_center_size(center, vec2(h.body, h.body)),
            &h.check,
            rgb(h.ink),
        );
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

use crate::config;
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Rect, Response, Sense, Stroke, Ui, Vec2};

pub fn property_text(ui: &mut Ui, rect: Rect, text: &str, color: egui::Color32) {
    ui.painter().with_clip_rect(rect).text(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().property_label_x,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        text,
        FontId::proportional(config::theme().metrics.properties_font_size),
        color,
    );
}

pub struct PropertyRowResponse {
    pub value_rect: Rect,
    pub name_rect: Rect,
    pub response: Response,
    pub reset_clicked: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn property_row(
    ui: &mut Ui,
    key: &str,
    depth: usize,
    split: f32,
    selected: bool,
    compound: Option<bool>,
    read_only: bool,
    can_reset: bool,
    tip: &str,
) -> PropertyRowResponse {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let (rect, response) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), m.properties_row_height + m.frame_line),
        Sense::click(),
    );
    let x = rect.left() + (rect.width() * split).round();
    let bottom = rect.bottom() - m.frame_line;
    let name_rect = Rect::from_min_max(rect.min, egui::pos2(x, bottom));
    let [left, right] = m.property_value_padding;
    let value_rect = Rect::from_min_max(
        egui::pos2((x + left).min(rect.right()), rect.top()),
        egui::pos2(
            (rect.right() - right).max((x + left).min(rect.right())),
            bottom,
        ),
    );
    if selected {
        ui.painter()
            .rect_filled(name_rect, 0.0, rgb(c.property_selected));
    }
    let grid = Stroke::new(m.frame_line, rgb(c.panel_dark));
    let y = rect.bottom() - m.frame_line / 2.0;
    ui.painter().line_segment(
        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
        grid,
    );
    ui.painter()
        .line_segment([name_rect.right_top(), name_rect.right_bottom()], grid);
    let indent = m.property_indent - m.tab_gap + depth as f32 * m.indent;
    let reset_rect = Rect::from_center_size(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().property_arrow_x,
            rect.center().y,
        ),
        Vec2::splat(crate::config::widget_metrics().property_icon_side),
    );
    let reset = can_reset.then(|| {
        ui.interact(
            reset_rect,
            egui::Id::new(("property_reset", key)),
            Sense::click(),
        )
    });
    if let Some(reset) = &reset {
        if ui.rect_contains_pointer(rect) {
            icons::paint(
                ui.painter(),
                reset_rect,
                "rotate-clockwise-2",
                rgb(if reset.hovered() { c.text } else { c.text_dim }),
            );
        }
        reset.clone().on_hover_text(sentez_types::text::get(
            "studio_property_row.reset_property_to_default",
        ));
    }
    if let Some(open) = compound {
        icons::paint(
            ui.painter(),
            Rect::from_center_size(
                egui::pos2(rect.min.x + indent + 2.0, rect.center().y),
                Vec2::splat(crate::config::widget_metrics().property_arrow_side),
            ),
            if open {
                "caret-down-filled"
            } else {
                "caret-right-filled"
            },
            rgb(c.text_dim),
        );
    }
    let label = key.rsplit('.').next().unwrap_or(key);
    ui.painter().with_clip_rect(name_rect).text(
        egui::pos2(
            rect.min.x
                + indent
                + if compound.is_some() {
                    m.indent
                } else {
                    m.tab_gap
                },
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(m.properties_font_size),
        rgb(if read_only { c.text_dim } else { c.text }),
    );
    if ui.rect_contains_pointer(name_rect) {
        egui::show_tooltip_text(
            ui.ctx(),
            ui.layer_id(),
            response.id.with("tip"),
            format!("{label}: {tip}"),
        );
    }
    PropertyRowResponse {
        value_rect,
        name_rect,
        response,
        reset_clicked: reset.as_ref().is_some_and(Response::clicked),
    }
}

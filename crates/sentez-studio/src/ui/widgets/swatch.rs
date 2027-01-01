use crate::config;
use crate::ui::rgb;
use egui::color_picker::{color_picker_color32, Alpha};
use egui::{Color32, Id, PopupCloseBehavior, Rect, Sense, Stroke, Ui, Vec2};

pub(crate) fn swatch_button(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    value: Option<[f32; 3]>,
    enabled: bool,
) -> (egui::Response, Color32) {
    let c = &config::theme().colors;
    let side = rect
        .height()
        .min(crate::config::widget_metrics().color_side);
    let sq = Rect::from_min_size(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().color_inset,
            rect.center().y - side / 2.0,
        ),
        Vec2::splat(side),
    );
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(sq.expand(2.0), id, sense);
    let fill = value.map_or(rgb(c.panel_alt), |v| {
        Color32::from_rgb(
            (v[0] * f32::from(u8::MAX)).round() as u8,
            (v[1] * f32::from(u8::MAX)).round() as u8,
            (v[2] * f32::from(u8::MAX)).round() as u8,
        )
    });
    ui.painter().rect_filled(sq, 1.0, fill);
    let border = if resp.hovered() && enabled {
        c.select
    } else {
        c.divider
    };
    ui.painter()
        .rect_stroke(sq, 1.0, Stroke::new(1.0_f32, rgb(border)));
    (resp, fill)
}

pub fn swatch_picker(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    value: Option<[f32; 3]>,
    enabled: bool,
) -> Option<[f32; 3]> {
    let (resp, fill) = swatch_button(ui, id, rect, value, enabled);
    let popup = id.with("picker");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    let mut out = None;
    egui::popup::popup_below_widget(
        ui,
        popup,
        &resp,
        PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            let mut col = fill;
            if color_picker_color32(ui, &mut col, Alpha::Opaque) {
                out = Some([
                    col.r() as f32 / f32::from(u8::MAX),
                    col.g() as f32 / f32::from(u8::MAX),
                    col.b() as f32 / f32::from(u8::MAX),
                ]);
            }
        },
    );
    out
}

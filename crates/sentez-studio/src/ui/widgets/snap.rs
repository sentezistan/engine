use super::{cell, checkbox, ribbon_button, ButtonSpec, CellEvent, CheckState};
use crate::config;
use crate::gizmo::{Pivot, Snap};
use crate::ui::{icons, rgb};
use egui::{Rect, Sense, Ui, Vec2};

pub struct RibbonControls<'a> {
    pub pivot: &'a mut Pivot,
    pub snap: &'a mut Snap,
}

fn leading_number(text: &str) -> Option<f32> {
    let text = text.trim();
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-')))
        .unwrap_or(text.len());
    text[..end].parse().ok().filter(|v: &f32| *v > 0.0)
}

fn pivot_button(ui: &mut Ui, pivot: &mut Pivot) {
    let snap = &config::ribbon().snap;
    let resp = ribbon_button(
        ui,
        &ButtonSpec {
            icon: &snap.mode_icon,
            label: pivot.label(),
            active: false,
            enabled: true,
            dropdown: true,
        },
    )
    .on_hover_text(sentez_types::text::get("studio_snap.pivot_which_axes_and"));
    let popup = ui.id().with("pivot_popup");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(popup));
    }
    egui::popup::popup_below_widget(
        ui,
        popup,
        &resp,
        egui::PopupCloseBehavior::CloseOnClick,
        |ui| {
            ui.set_min_width(crate::config::widget_metrics().snap_min_width);
            for p in Pivot::ALL {
                if ui.selectable_label(*pivot == p, p.label()).clicked() {
                    *pivot = p;
                }
            }
        },
    );
}

#[allow(clippy::too_many_arguments)]
fn step_row(
    ui: &mut Ui,
    top: Rect,
    icon: &str,
    on: &mut bool,
    value: &mut f32,
    suffix: &str,
    decimals: usize,
    id: &str,
) {
    let c = &config::theme().colors;
    let check = Rect::from_min_size(
        top.min + Vec2::new(2.0, crate::config::widget_metrics().snap_icon_y),
        Vec2::new(
            crate::config::widget_metrics().snap_icon_side,
            crate::config::widget_metrics().snap_icon_side,
        ),
    );
    let state = if *on { CheckState::On } else { CheckState::Off };
    if checkbox(ui, check, state, true).clicked() {
        *on = !*on;
    }
    icons::paint(
        ui.painter(),
        Rect::from_min_size(
            top.min
                + Vec2::new(
                    crate::config::widget_metrics().snap_icon_x,
                    crate::config::widget_metrics().snap_icon_y,
                ),
            Vec2::splat(crate::config::widget_metrics().snap_icon_side),
        ),
        icon,
        rgb(c.text_dim),
    );
    let field = Rect::from_min_size(
        top.min + Vec2::new(crate::config::widget_metrics().snap_field_x, 2.0),
        Vec2::new(
            crate::config::widget_metrics().snap_field_width,
            crate::config::widget_metrics().snap_field_height,
        ),
    );
    ui.painter().rect_filled(
        field,
        crate::config::widget_metrics().snap_radius,
        rgb(c.panel_alt),
    );
    let text = format!("{:.*}{}", decimals, value, suffix);
    match cell(ui, ui.id().with(id), field, &text, rgb(c.text), true, true) {
        CellEvent::Commit(t) => {
            if let Some(v) = leading_number(&t) {
                *value = v;
            }
        }
        CellEvent::Scrub(dx) => {
            *value = ((*value
                + dx * crate::config::widget_metrics().snap_speed
                    * (*value).max(crate::config::widget_metrics().snap_scale_floor))
            .max(crate::config::widget_metrics().snap_min)
                * crate::config::widget_metrics().snap_rounding_factor)
                .round()
                / crate::config::widget_metrics().snap_rounding_factor;
        }
        CellEvent::Idle => {}
    }
}

pub fn snap_widget(ui: &mut Ui, controls: &mut RibbonControls) {
    let cfg = &config::ribbon().snap;
    pivot_button(ui, controls.pivot);
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(
            crate::config::widget_metrics().snap_width,
            config::theme().metrics.ribbon_button_height,
        ),
        Sense::hover(),
    );
    let row = |n: f32| {
        Rect::from_min_size(
            rect.min + Vec2::new(0.0, 2.0 + n * crate::config::widget_metrics().snap_stride),
            Vec2::new(
                crate::config::widget_metrics().snap_width,
                crate::config::widget_metrics().snap_row_height,
            ),
        )
    };
    let snap = &mut *controls.snap;
    let previous = crate::units::meters(snap.move_step);
    let mut distance = previous;
    step_row(
        ui,
        row(0.0),
        "arrows-move",
        &mut snap.move_on,
        &mut distance,
        &cfg.move_suffix,
        cfg.move_decimals,
        "snap_move",
    );
    if previous != distance {
        snap.move_step = crate::units::world(distance);
    }
    step_row(
        ui,
        row(1.0),
        "rotate-clockwise-2",
        &mut snap.rotate_on,
        &mut snap.rotate_step,
        &cfg.rotate_suffix,
        1,
        "snap_rotate",
    );
}

#[cfg(test)]
mod tests {
    use super::leading_number;

    #[test]
    fn parses_numbers_with_unit_suffixes() {
        assert_eq!(leading_number("2.5 m"), Some(2.5));
        assert_eq!(leading_number("45°"), Some(45.0));
        assert_eq!(leading_number("abc"), None);
        assert_eq!(leading_number("0"), None);
    }
}

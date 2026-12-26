use super::ActionStateFn;
use crate::config::{self, MenuItem};
use crate::ui::{icons, rgb};
use egui::{Align2, FontId, Sense, Ui};

#[derive(Clone, Copy)]
pub struct RowStyle {
    pub label_width: f32,
}

pub fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = FontId::proportional(config::theme().metrics.font_size);
    ui.fonts(|f| {
        f.layout_no_wrap(text.to_owned(), font, egui::Color32::WHITE)
            .size()
            .x
    })
}

pub fn menu_row(
    ui: &mut Ui,
    label: &str,
    shortcut: &str,
    enabled: bool,
    checked: bool,
    style: &RowStyle,
) -> bool {
    let c = &config::theme().colors;
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(
            ui.available_width(),
            crate::config::widget_metrics().menu_row_height,
        ),
        sense,
    );
    let painter = ui.painter();
    if enabled && resp.hovered() {
        painter.rect_filled(rect, 2.0, rgb(c.hover_bg));
    }
    let color = if enabled {
        rgb(c.text)
    } else {
        rgb(c.text_dim).gamma_multiply(crate::config::widget_metrics().menu_dim_opacity)
    };
    if checked {
        let icon = egui::Rect::from_center_size(
            egui::pos2(
                rect.min.x + crate::config::widget_metrics().menu_icon_x,
                rect.center().y,
            ),
            egui::vec2(
                crate::config::widget_metrics().menu_icon_side,
                crate::config::widget_metrics().menu_icon_side,
            ),
        );
        icons::paint(painter, icon, "check", color);
    }
    let font = FontId::proportional(config::theme().metrics.font_size);
    painter.text(
        egui::pos2(
            rect.min.x + crate::config::widget_metrics().menu_label_x,
            rect.center().y,
        ),
        Align2::LEFT_CENTER,
        label,
        font.clone(),
        color,
    );
    if !shortcut.is_empty() {
        painter.text(
            egui::pos2(
                rect.min.x
                    + crate::config::widget_metrics().menu_label_x
                    + style.label_width
                    + crate::config::widget_metrics().menu_shortcut_gap,
                rect.center().y,
            ),
            Align2::LEFT_CENTER,
            shortcut,
            font,
            rgb(c.text_dim),
        );
    }
    enabled && resp.clicked()
}

pub fn min_menu_width(label_width: f32, shortcut_width: f32) -> f32 {
    let m = config::theme().metrics.menu_min_width;
    let shortcut = if shortcut_width > 0.0 {
        crate::config::widget_metrics().menu_shortcut_gap + shortcut_width
    } else {
        0.0
    };
    m.max(
        crate::config::widget_metrics().menu_label_x
            + label_width
            + shortcut
            + crate::config::widget_metrics().menu_end_padding,
    )
}

/// The menus, left to right. Returns the chosen action and where the last menu ends.
pub fn menu_bar(ui: &mut Ui, state: ActionStateFn) -> (Option<String>, f32) {
    let mut action = None;
    let w = crate::config::window();
    let mut end = ui.cursor().left();
    egui::menu::bar(ui, |ui| {
        ui.spacing_mut().interact_size.y = w.menu_height;
        ui.spacing_mut().button_padding.x = w.menu_padding;
        ui.set_min_height(w.menu_height);
        super::logo(ui, sentez_project::brand::TOP_BAR_LOGO_HEIGHT);
        for menu in &config::menus().menu {
            let response =
                ui.menu_button(&menu.name, |ui| items(ui, &menu.item, state, &mut action));
            end = response.response.rect.right();
        }
    });
    (action, end)
}

fn items(ui: &mut Ui, list: &[MenuItem], state: ActionStateFn, out: &mut Option<String>) {
    let label_w = list
        .iter()
        .filter_map(|i| i.label.as_deref())
        .map(|l| text_width(ui, l))
        .fold(0.0, f32::max);
    let shortcut_w = list
        .iter()
        .filter_map(|i| i.shortcut.as_deref())
        .map(|s| text_width(ui, s))
        .fold(0.0, f32::max);
    ui.set_width(min_menu_width(label_w, shortcut_w));
    let style = RowStyle {
        label_width: label_w,
    };
    for item in list {
        if item.separator {
            ui.separator();
            continue;
        }
        let label = item.label.as_deref().unwrap_or("");
        if item.dynamic.as_deref() == Some("insertables") {
            ui.menu_button(label, |ui| {
                for ins in config::insertables() {
                    if ui.button(&ins.class).clicked() {
                        *out = Some(format!("insert.{}", ins.class));
                        ui.close_menu();
                    }
                }
            });
        } else if item.action.is_none() {
            if item.sub.is_empty() {
                ui.add_enabled(false, egui::Button::new(label));
            } else {
                ui.menu_button(label, |ui| items(ui, &item.sub, state, out));
            }
        } else if let Some(action) = &item.action {
            let st = state(action);
            let enabled = !item.disabled && st.enabled;
            if menu_row(
                ui,
                label,
                &ui.ctx()
                    .data(|d| {
                        d.get_temp::<crate::shortcuts::Keys>(egui::Id::new("shortcut_labels"))
                    })
                    .and_then(|m| m.get(action).cloned())
                    .or_else(|| item.shortcut.clone())
                    .unwrap_or_default(),
                enabled,
                st.checked,
                &style,
            ) {
                *out = Some(action.clone());
                ui.close_menu();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::min_menu_width;

    #[test]
    fn menu_width_accounts_for_shortcuts_and_studio_minimum() {
        assert!(min_menu_width(10.0, 5.0) >= crate::config::theme().metrics.menu_min_width);
        assert!(min_menu_width(500.0, 50.0) > 500.0);
    }
}

#[test]
fn menu_mark_fits_caption() {
    let w = config::window();
    assert!(sentez_project::brand::TOP_BAR_LOGO_HEIGHT <= w.menu_height);
    assert_eq!(w.caption_height, w.menu_height + 2.0 * w.margin[1]);
}

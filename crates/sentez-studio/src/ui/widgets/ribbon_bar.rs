use super::{ribbon_button, snap_widget, ButtonSpec, RibbonControls};
use crate::config;
use crate::ui::rgb;
use crate::ui::widgets::ActionStateFn;
use egui::{Sense, Ui, Vec2};

fn divider(ui: &mut Ui) {
    let m = &config::theme().metrics;
    ui.add_space(crate::config::widget_metrics().ribbon_gap);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, m.ribbon_divider_height), Sense::hover());
    ui.painter()
        .rect_filled(rect, 0.0, rgb(config::theme().colors.divider));
    ui.add_space(crate::config::widget_metrics().ribbon_gap);
}

pub fn ribbon(
    ui: &mut Ui,
    tab: usize,
    state: ActionStateFn,
    controls: &mut RibbonControls,
) -> Option<String> {
    let mut clicked = None;
    let tab = config::ribbon().tab.get(tab)?;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(config::theme().metrics.ribbon_spacing, 0.0);
        for item in &tab.item {
            match item.kind.as_deref() {
                Some("divider") => divider(ui),
                Some("snap") => snap_widget(ui, controls),
                _ => {
                    let (Some(icon), Some(label), Some(action)) =
                        (&item.icon, &item.label, &item.action)
                    else {
                        continue;
                    };
                    let st = state(action);
                    let enabled = !item.disabled && st.enabled;
                    let resp = ribbon_button(
                        ui,
                        &ButtonSpec {
                            icon,
                            label,
                            active: st.checked,
                            enabled,
                            dropdown: item.dropdown,
                        },
                    );
                    if !enabled {
                        resp.on_hover_text(sentez_types::text::fill(
                            "studio_ribbon_bar.not_in_sentez_engine",
                            &[&label],
                        ));
                    } else if resp.clicked() {
                        clicked = Some(action.clone());
                    }
                }
            }
        }
    });
    clicked
}

use egui::{Id, Rect, Slider, Ui};

#[allow(clippy::too_many_arguments)]
pub fn number_slider(
    ui: &mut Ui,
    _id: Id,
    rect: Rect,
    current: f64,
    min: f64,
    max: f64,
    step: f64,
    mixed: bool,
    enabled: bool,
) -> Option<f64> {
    let mut value = current.clamp(min, max);
    let slider = Slider::new(&mut value, min..=max)
        .step_by(step)
        .show_value(!mixed)
        .text(if mixed {
            sentez_types::text::get("studio_slider.mixed")
        } else {
            ""
        });
    let response = ui.add_enabled_ui(enabled, |ui| {
        let width = (rect.width()
            - crate::config::theme().metrics.number_field
            - ui.spacing().item_spacing.x)
            .max(0.);
        ui.spacing_mut().slider_width = width;
        ui.put(rect, slider).on_hover_text(sentez_types::text::get(
            "studio_slider.drag_to_change_double",
        ))
    });
    // The slider snaps what it shows to `step` and calls that a change; only the user may write.
    let r = response.inner;
    let touched = r.dragged() || r.clicked() || r.drag_stopped() || r.has_focus() || r.lost_focus();
    (touched && r.changed()).then_some(value)
}

#[cfg(test)]
mod tests {
    #[test]
    fn slider_configuration_is_ordered() {
        for slider in &crate::config::properties_layout().slider {
            assert!(slider.min < slider.max, "{}", slider.property);
            assert!(slider.step > 0.0, "{}", slider.property);
        }
    }
}

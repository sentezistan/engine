use super::class_row;
use crate::config;
use crate::panels::properties::Candidate;
use egui::{Context, TextEdit};
use sentez_types::InstanceId;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceChoice {
    Clear,
    Set(InstanceId),
}

pub fn reference_picker(
    ctx: &Context,
    open: &mut bool,
    expected_class: &str,
    query: &mut String,
    candidates: &[Candidate],
) -> Option<ReferenceChoice> {
    if ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        *open = false;
        return None;
    }
    let mut choice = None;
    egui::Window::new(sentez_types::text::fill(
        "studio_reference_picker.select",
        &[&expected_class],
    ))
    .open(open)
    .constrain_to(ctx.screen_rect())
    .collapsible(false)
    .resizable(true)
    .default_size([
        crate::config::widget_metrics().reference_width,
        crate::config::widget_metrics().reference_height,
    ])
    .show(ctx, |ui| {
        ui.add(
            TextEdit::singleline(query)
                .hint_text(sentez_types::text::get(
                    "studio_reference_picker.filter_by_name_or",
                ))
                .desired_width(f32::INFINITY),
        );
        let clear = crate::config::ui_text().actions.clear_reference.as_str();
        if ui.button(clear).clicked() {
            choice = Some(ReferenceChoice::Clear);
        }
        ui.separator();
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                for candidate in candidates {
                    let (icon, color) =
                        config::class_icon(&sentez_reflection::embedded(), &candidate.class);
                    let label = format!("{}  —  {}", candidate.name, candidate.class);
                    if class_row(ui, &label, icon, color).clicked() {
                        choice = Some(ReferenceChoice::Set(candidate.id));
                    }
                }
                if candidates.is_empty() {
                    ui.weak(sentez_types::text::get(
                        "studio_reference_picker.no_matching_instances",
                    ));
                }
            });
    });
    choice
}

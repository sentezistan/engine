//! Project settings edit the same reflected properties as the Properties panel.
use crate::config::project_settings::{project_settings, Field};
use crate::{app::StudioApp, session::EditorSession};
use sentez_types::{InstanceId, Variant};
mod input_actions;
mod packages;

impl StudioApp {
    pub(crate) fn project_settings_dialog(&mut self, ctx: &egui::Context) {
        if !self.project_settings_open {
            return;
        }
        let settings = project_settings();
        let session = &mut self.session;
        egui::Window::new(settings.title.as_str())
            .open(&mut self.project_settings_open)
            .collapsible(false)
            .vscroll(true)
            .constrain_to(ctx.screen_rect())
            .show(ctx, |ui| {
                if session.is_playing() {
                    ui.label(&settings.playing);
                    return;
                }
                ui.weak(&settings.description);
                ui.collapsing(&settings.actions.title, |ui| {
                    input_actions::show(ui, session, &settings.actions);
                });
                ui.collapsing(&settings.packages.title, |ui| {
                    packages::show(ui, session, &settings.packages);
                });
                for group in &settings.group {
                    let id = session.dm.borrow().find_service(&group.service);
                    let Some(id) = id else { continue };
                    ui.separator();
                    ui.heading(&group.label);
                    egui::Grid::new(&group.service).show(ui, |ui| {
                        for field in &group.fields {
                            field.show(ui, session, id, &group.service);
                        }
                    });
                }
            });
    }
}

impl Field {
    fn show(&self, ui: &mut egui::Ui, session: &mut EditorSession, id: InstanceId, class: &str) {
        let current = session.dm.borrow().property(id, &self.key);
        let Some(mut value) = current else { return };
        let default = session.dm.borrow().db().default_value(class, &self.key);
        ui.label(&self.label);
        let changed = match &mut value {
            Variant::Bool(flag) => ui.checkbox(flag, "").changed(),
            Variant::Float(number) => {
                let mut editor = egui::DragValue::new(number);
                if let Some(speed) = self.speed {
                    editor = editor.speed(speed);
                }
                if let Some(min) = self.minimum {
                    editor = editor.range(min..=f64::MAX);
                }
                ui.add(editor).changed() && number.is_finite()
            }
            _ => false,
        };
        let reset = default.as_ref().is_some_and(|v| *v != value);
        let button = egui::Button::new(project_settings().reset.as_str());
        if ui.add_enabled(reset, button).clicked() {
            if let Some(original) = default {
                session.set_property(id, &self.key, original);
            }
        } else if changed {
            session.set_property(id, &self.key, value);
        }
        ui.end_row();
    }
}

#[cfg(test)]
mod tests;

//! Show the last encoded request without rebuilding the scene when the draft changes.
use super::{budget, Assistant};
use crate::{config, session::EditorSession, ui::widgets::assistant};
use egui::{Align, Layout, Ui};

#[derive(Default)]
pub(super) struct Selection {
    key: Option<(u64, u64, sentez_types::InstanceId)>,
    path: String,
}

impl Selection {
    fn label(&mut self, s: &EditorSession, id: sentez_types::InstanceId) -> &str {
        let dm = s.dm.borrow();
        let key = (s.documents.epoch, dm.revision(), id);
        if self.key != Some(key) {
            self.path = dm.full_name(id);
            self.key = Some(key);
        }
        &self.path
    }
}

impl Assistant {
    pub(super) fn context_strip(&mut self, ui: &mut Ui, s: &EditorSession) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        let usage = self.usage.unwrap_or_default();
        let limit = m.context_tokens.max(1);
        let fraction = (usage.total as f32 / limit as f32).min(1.);
        ui.horizontal(|ui| {
            ui.set_height(m.tool_size);
            ui.add_space(m.header_inset);
            if let Some(&id) = s.selection.first() {
                let path = self.meter_selection.label(s, id);
                let extra = s.selection.len().min(m.selection_limit).saturating_sub(1);
                let width =
                    (ui.available_width() - m.tool_size - m.header_inset - m.content_margin)
                        .max(1.);
                assistant::selection_chip(ui, path, extra, width);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add_space(m.header_inset);
                let response =
                    assistant::context_ring(ui, fraction).on_hover_text(&t.context_title);
                let id = response.id.with("context");
                if response.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(id));
                }
                egui::popup::popup_above_or_below_widget(
                    ui,
                    id,
                    &response,
                    egui::AboveOrBelow::Above,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_width(m.popup_width);
                        ui.strong(&t.context_title);
                        ui.small(&t.context_estimate);
                        ui.add(egui::ProgressBar::new(fraction).show_percentage());
                        let row = |ui: &mut Ui, name: &str, value: usize| {
                            ui.horizontal(|ui| {
                                ui.weak(name);
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    ui.label(value.to_string());
                                });
                            });
                        };
                        if self.usage.is_none() {
                            ui.small(&t.context_empty);
                        } else {
                            row(ui, &t.context_system, usage.system);
                            row(
                                ui,
                                &t.context_messages,
                                usage.total.saturating_sub(usage.system),
                            );
                            row(ui, &t.context_used, usage.total);
                            row(ui, &t.context_left, limit.saturating_sub(usage.total));
                            if usage.removed_turns > 0 {
                                row(ui, &t.context_removed, usage.removed_turns);
                            }
                            if usage.compacted > 0 {
                                row(ui, &t.context_compacted, usage.compacted);
                            }
                        }
                        if !self.prompt.is_empty() {
                            row(ui, &t.context_draft, budget::tokens(self.prompt.len()));
                        }
                        if !self.history.turns.is_empty()
                            && self.pending.is_none()
                            && self.proposal.is_none()
                            && self.editing.is_none()
                            && !self.files.visible()
                        {
                            ui.separator();
                            if assistant::pill(ui, &t.clear, false).clicked() {
                                self.new_chat();
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        }
                    },
                );
            });
        });
    }
}

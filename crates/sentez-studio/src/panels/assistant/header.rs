use super::Assistant;
use crate::config;
use egui::Ui;

impl Assistant {
    pub(super) fn header(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let side = m.tool_size;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = m.gap;
            ui.set_height(m.header_height);
            ui.add_space(m.header_inset);
            ui.spacing_mut().button_padding.x = m.inset;
            let title = self
                .history
                .first()
                .map(|(user, _)| {
                    user.lines()
                        .next()
                        .unwrap_or_default()
                        .chars()
                        .take(m.name_limit)
                        .collect::<String>()
                })
                .unwrap_or_else(|| t.clear.clone());
            let limit = (ui.available_width() - m.compose_height - m.header_inset).max(m.tool_size);
            crate::ui::widgets::assistant::menu(ui, &title, limit, |ui| {
                ui.set_width(m.popup_width);
                ui.weak(&t.history);
                ui.small(&t.archive_note);
                if ui.button(&t.clear).clicked() {
                    self.new_chat();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                let mut change = None;
                for (i, chat) in self.chats.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if crate::ui::widgets::icon_button(ui, "trash", side, &t.remove).clicked() {
                            change = Some((i, false));
                        }
                        if ui
                            .selectable_label(
                                false,
                                chat[0]
                                    .0
                                    .chars()
                                    .take(config::assistant().selection_limit)
                                    .collect::<String>(),
                            )
                            .clicked()
                        {
                            change = Some((i, true));
                        }
                    });
                }
                if let Some((i, open)) = change {
                    self.changed = true;
                    let chat = self.chats.remove(i);
                    if open {
                        self.new_chat();
                        self.history = chat;
                    }
                    ui.memory_mut(|mem| mem.close_popup());
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(m.header_inset);
                let more = crate::ui::widgets::icon_button(ui, "dots", side, &t.provider_options);
                let popup = more.id.with("options");
                if more.clicked() {
                    ui.memory_mut(|mem| mem.toggle_popup(popup));
                }
                egui::popup_below_widget(
                    ui,
                    popup,
                    &more,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_width(m.popup_width);
                        ui.weak(&t.provider_options);
                        if !self.provider.model.is_empty() {
                            ui.label(&self.provider.model);
                        }
                        ui.separator();
                        if ui.button(&t.providers).clicked() {
                            self.settings.open = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
                if crate::ui::widgets::icon_button(ui, "plus", side, &t.clear).clicked() {
                    self.new_chat();
                }
                if self.pending.is_some() {
                    ui.spinner();
                } else {
                    let ready = !self.provider.model.is_empty();
                    crate::ui::widgets::assistant::status(ui, ready).on_hover_text(if ready {
                        &self.provider.model
                    } else {
                        &t.not_configured
                    });
                }
            });
        });
        ui.separator();
    }
}

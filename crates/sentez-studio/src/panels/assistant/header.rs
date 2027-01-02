use super::Assistant;
use crate::config;
use crate::ui::widgets::{
    assistant::{field, menu},
    icon_button,
};
use egui::Ui;

#[derive(Default)]
pub(super) struct Picker {
    filter: String,
    rename: Option<String>,
    removing: Option<Option<usize>>,
}

impl Assistant {
    fn chat_picker(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        ui.set_width(m.popup_width);
        ui.horizontal(|ui| {
            ui.strong(&t.history);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if icon_button(ui, "plus", m.tool_size, &t.clear).clicked() {
                    self.new_chat();
                    ui.memory_mut(|mem| mem.close_popup());
                }
            });
        });
        if let Some(target) = self.picker.removing {
            let chat = target.map_or(&self.history, |i| &self.chats[i]);
            ui.label(egui::RichText::new(chat.name()).strong());
            ui.horizontal_wrapped(|ui| {
                if ui.button(&t.confirm).clicked() {
                    self.remove_chat(target);
                    self.picker = Picker::default();
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(&t.cancel_edit).clicked() {
                    self.picker.removing = None;
                }
            });
            return;
        }
        if let Some(name) = &mut self.picker.rename {
            let response = field(ui, name, &t.rename_chat, false);
            let enter = response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let title = name.trim().chars().take(m.name_limit).collect::<String>();
            ui.horizontal(|ui| {
                if ui.button(&t.rename_chat).clicked() || enter {
                    self.history.title = title;
                    self.changed = true;
                    self.picker.rename = None;
                    ui.memory_mut(|mem| mem.close_popup());
                }
                if ui.button(&t.cancel_edit).clicked() {
                    self.picker.rename = None;
                }
            });
            return;
        }
        if !self.chats.is_empty() {
            field(ui, &mut self.picker.filter, &t.search_chats, false);
        }
        let filter = self.picker.filter.trim().to_lowercase();
        let mut open = None;
        egui::ScrollArea::vertical()
            .max_height(m.preview_height)
            .show(ui, |ui| {
                let entries = std::iter::once((None, &self.history)).chain(
                    self.chats
                        .iter()
                        .enumerate()
                        .map(|(i, chat)| (Some(i), chat)),
                );
                for (index, chat) in entries {
                    if chat.turns.is_empty()
                        || (!filter.is_empty() && !chat.name().to_lowercase().contains(&filter))
                    {
                        continue;
                    }
                    ui.push_id(index, |ui| {
                        ui.horizontal(|ui| {
                            if icon_button(ui, "trash", m.tool_size, &t.remove).clicked() {
                                self.picker.removing = Some(index);
                            }
                            if index.is_none()
                                && icon_button(ui, "pencil", m.tool_size, &t.rename_chat).clicked()
                            {
                                self.picker.rename = Some(chat.name().to_owned());
                            }
                            let label = egui::Button::new(chat.name())
                                .selected(index.is_none())
                                .truncate();
                            if ui.add(label).on_hover_text(chat.name()).clicked() {
                                open = index;
                                ui.memory_mut(|mem| mem.close_popup());
                            }
                        });
                    });
                }
            });
        ui.small(&t.archive_note);
        if let Some(index) = open {
            self.open_chat(index);
        }
    }
}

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
                .name()
                .chars()
                .take(m.name_limit)
                .collect::<String>();
            let limit = (ui.available_width() - m.compose_height - m.header_inset).max(m.tool_size);
            let idle = self.pending.is_none() && self.proposal.is_none() && self.editing.is_none();
            let can_switch = idle
                && !self.files.visible()
                && (!self.history.turns.is_empty() || self.prompt.is_empty());
            ui.add_enabled_ui(can_switch, |ui| {
                let response = menu(ui, &title, limit, false, |ui| self.chat_picker(ui));
                if response.clicked() {
                    self.picker = Picker::default();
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
                        ui.horizontal(|ui| {
                            crate::ui::widgets::assistant::status(
                                ui,
                                !self.provider.model.is_empty(),
                            );
                            ui.strong(&t.provider_options);
                        });
                        if !self.provider.model.is_empty() {
                            ui.label(&self.provider.model);
                        }
                        ui.separator();
                        if ui
                            .add_enabled(idle, egui::Button::new(&t.providers))
                            .clicked()
                        {
                            self.settings.open = true;
                            ui.memory_mut(|mem| mem.close_popup());
                        }
                    },
                );
                if ui
                    .add_enabled_ui(can_switch, |ui| icon_button(ui, "plus", side, &t.clear))
                    .inner
                    .clicked()
                {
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

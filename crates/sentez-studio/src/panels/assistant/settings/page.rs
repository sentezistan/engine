//! Inline provider cards. Each field uses the card's stable egui scope.
use super::{Assistant, Card, Profile, Protocol};
use crate::{
    config,
    ui::{
        rgb,
        widgets::{
            assistant::{field, pill, status},
            icon_button,
        },
    },
};
use egui::{RichText, ScrollArea, Ui};

fn caption(ui: &mut Ui, label: &str) {
    ui.label(
        RichText::new(label)
            .size(config::assistant().caption_font)
            .color(rgb(config::theme().colors.text_dim)),
    );
}
enum Action {
    Save,
    Activate,
    Remove,
}

impl Assistant {
    pub(in crate::panels::assistant) fn provider_page(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let mut back = false;
        let mut refresh = false;
        ScrollArea::vertical()
            .id_salt("providers")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = egui::Vec2::splat(m.field_gap);
                ui.horizontal_wrapped(|ui| {
                    back = pill(ui, &t.back, false).clicked();
                    ui.label(RichText::new(&t.providers).size(m.greeting_font).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        refresh = icon_button(ui, "refresh", m.tool_size, &t.discover).clicked();
                    });
                });
                ui.add_space(m.field_gap);
                let count = config::assistant().native_providers.len();
                for index in 0..count {
                    self.draw_card(ui, index, refresh);
                }
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&t.compatible).size(m.chip_font).strong());
                    if pill(ui, &t.blank, true).clicked() {
                        self.settings.cards.push(Card::custom(Profile::default()));
                    }
                });
                if self.settings.cards.len() == count {
                    caption(ui, &t.add_custom);
                    ui.horizontal_wrapped(|ui| {
                        for [name, base] in &m.presets {
                            if pill(ui, name, false).clicked() {
                                self.settings.cards.push(Card::custom(Profile {
                                    name: name.clone(),
                                    base: base.clone(),
                                    ..Default::default()
                                }));
                            }
                        }
                    });
                }
                let mut index = count;
                while index < self.settings.cards.len() {
                    let len = self.settings.cards.len();
                    self.draw_card(ui, index, refresh);
                    if len == self.settings.cards.len() {
                        index += 1;
                    }
                }
                caption(ui, &t.settings_hint);
            });
        if back {
            self.settings.hide_keys();
            self.settings.open = false;
        }
    }
    fn draw_card(&mut self, ui: &mut Ui, index: usize, refresh: bool) {
        let card = &mut self.settings.cards[index];
        let active = card.saved.is_some() && card.saved == self.settings.identity;
        if refresh && card.saved.is_some() && !card.dirty {
            card.start(ui.ctx().clone(), false)
        }
        let refreshed = card.poll();
        let had_key = !card.key.is_empty();
        let action = ui.push_id(index, |ui| card.draw(ui, active)).inner;
        if active && had_key && card.key.is_empty() {
            self.provider.key.clear();
        }
        if refreshed && active {
            self.settings.models.clone_from(&card.models);
            if card.dirty && action.is_none() && self.pending.is_none() && self.proposal.is_none() {
                if let Err(error) = self.commit_card(index, false) {
                    self.settings.cards[index].status = Some(Err(error));
                }
            }
        }
        match action {
            Some(Action::Remove) => {
                if let Err(error) = self.remove_card(index) {
                    self.settings.cards[index].status = Some(Err(error));
                }
            }
            Some(kind) => {
                let activate = matches!(kind, Action::Activate);
                let result = self.commit_card(index, activate);
                if activate && result.is_ok() {
                    self.settings.hide_keys();
                    self.settings.open = false;
                }
                self.settings.cards[index].status = Some(result);
            }
            None => {}
        }
    }
}

impl Card {
    fn draw(&mut self, ui: &mut Ui, active: bool) -> Option<Action> {
        let m = config::assistant();
        let c = &config::theme().colors;
        let t = &config::ui_text().assistant;

        let mut action = None;
        let frame = egui::Frame::none()
            .inner_margin(m.inset)
            .rounding(m.chip_radius)
            .fill(rgb(c.panel_dark))
            .stroke(egui::Stroke::new(1_f32, rgb(c.divider)))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = m.gap;
                ui.horizontal(|ui| {
                    let label = if self.profile.name.is_empty() {
                        &t.add_endpoint
                    } else {
                        &self.profile.name
                    };
                    if active {
                        status(ui, true).on_hover_text(&t.active);
                    }
                    let width = (ui.available_width() - m.tool_size - m.field_gap).max(1.);
                    ui.allocate_ui_with_layout(
                        egui::vec2(width, m.tool_size),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| {
                            ui.add(
                                egui::Label::new(RichText::new(label).size(m.chip_font).strong())
                                    .truncate(),
                            );
                        },
                    );
                    if !self.builtin
                        && icon_button(ui, "trash", m.tool_size, &t.remove_provider).clicked()
                    {
                        self.confirm = !self.confirm;
                    }
                });
                if self.confirm {
                    ui.horizontal_wrapped(|ui| {
                        if pill(ui, &t.confirm, true).clicked() {
                            action = Some(Action::Remove)
                        }
                        if pill(ui, &t.cancel_edit, false).clicked() {
                            self.confirm = false;
                        }
                    });
                }
                let mut lost = false;
                if !self.builtin {
                    caption(ui, &t.profile_name);
                    let response = field(ui, &mut self.profile.name, &t.custom, false);
                    if std::mem::take(&mut self.focus) {
                        response.request_focus();
                    }
                    self.dirty |= response.changed();
                    lost |= response.lost_focus();
                    lost |= self.base_field(ui);
                }
                caption(ui, &t.key_title);
                let response = ui
                    .horizontal(|ui| {
                        let width =
                            (ui.available_width() - m.tool_size - ui.spacing().item_spacing.x)
                                .max(1.);
                        let response = ui
                            .allocate_ui_with_layout(
                                egui::vec2(width, m.tool_size),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| field(ui, &mut self.key, &t.key_placeholder, !self.visible),
                            )
                            .inner;
                        let (icon, hint) = if self.visible {
                            ("eye-off", &t.hide_key)
                        } else {
                            ("eye", &t.show_key)
                        };
                        if icon_button(ui, icon, m.tool_size, hint)
                            .on_hover_text(&t.key)
                            .clicked()
                        {
                            self.visible = !self.visible;
                        }
                        response
                    })
                    .inner;
                if response.changed() {
                    self.reset_connection();
                }
                lost |= response.lost_focus();
                if self.builtin
                    && matches!(self.profile.protocol, Protocol::Chat | Protocol::Responses)
                {
                    lost |= self.base_field(ui);
                }
                caption(ui, &t.model_title);
                let model = field(ui, &mut self.profile.model, &t.model, false);
                if model.changed() {
                    self.dirty = true;
                    self.status = None;
                    self.cancel();
                }
                lost |= model.lost_focus();
                if !self.models.is_empty() {
                    egui::ComboBox::from_id_salt("models")
                        .width(ui.available_width())
                        .selected_text(&t.auto)
                        .show_ui(ui, |ui| {
                            for name in &self.models {
                                if ui
                                    .selectable_label(self.profile.model == *name, name)
                                    .clicked()
                                {
                                    self.profile.model.clone_from(name);
                                    self.dirty = true;
                                    lost = true;
                                    ui.close_menu();
                                }
                            }
                        });
                }
                let before = (self.profile.protocol, self.profile.disable_stream);
                self.details(ui);
                lost |= before != (self.profile.protocol, self.profile.disable_stream);
                ui.horizontal_wrapped(|ui| {
                    if self.busy() {
                        ui.spinner();
                        if pill(ui, &t.cancel, false).clicked() {
                            self.cancel();
                        }
                    } else {
                        if icon_button(ui, "refresh", m.tool_size, &t.discover).clicked() {
                            self.start(ui.ctx().clone(), false);
                        }
                        if pill(ui, &t.test_connection, false)
                            .on_hover_text(&t.test_hint)
                            .clicked()
                        {
                            self.start(ui.ctx().clone(), true);
                        }
                        if !active && pill(ui, &t.use_provider, true).clicked() {
                            action = Some(Action::Activate)
                        }
                        if active && self.dirty && pill(ui, &t.apply_settings, false).clicked() {
                            action = Some(Action::Save)
                        }
                    }
                });
                if self.busy() {
                    caption(ui, &t.loading_models)
                } else {
                    match &self.status {
                        Some(Err(error)) => {
                            ui.colored_label(rgb(c.error), error);
                        }
                        Some(Ok(msg)) => caption(ui, msg),
                        None if self.saved.is_none() => caption(ui, &t.not_configured),
                        None => {}
                    }
                }
                if lost && self.dirty && action.is_none() && !self.profile.base.trim().is_empty() {
                    action = Some(Action::Save)
                }
            });
        if std::mem::take(&mut self.show) {
            frame.response.scroll_to_me(Some(egui::Align::Min));
        }
        action
    }
    fn base_field(&mut self, ui: &mut Ui) -> bool {
        let t = &config::ui_text().assistant;
        caption(ui, &t.address);
        let mut address = self.profile.base.clone();
        let response = field(ui, &mut address, &t.base, false);
        if response.changed() {
            self.address(address);
        }
        response.lost_focus()
    }
    fn details(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        ui.collapsing(&t.advanced, |ui| {
            let current = self.profile.protocol;
            if !self.builtin || matches!(current, Protocol::Chat | Protocol::Responses) {
                caption(ui, &t.protocol);
                egui::ComboBox::from_id_salt("protocol")
                    .width(ui.available_width())
                    .selected_text(&t.protocols[current as usize])
                    .show_ui(ui, |ui| {
                        for &protocol in Protocol::ALL {
                            if self.builtin
                                && !matches!(protocol, Protocol::Chat | Protocol::Responses)
                            {
                                continue;
                            }
                            if ui
                                .selectable_value(
                                    &mut self.profile.protocol,
                                    protocol,
                                    &t.protocols[protocol as usize],
                                )
                                .changed()
                            {
                                self.reset_connection();
                            }
                        }
                    });
            }
            self.dirty |= ui
                .checkbox(&mut self.profile.disable_stream, &t.disable_stream)
                .changed();
            #[cfg(windows)]
            {
                caption(ui, &t.vault);
                if self.saved.is_some() && ui.small_button(&t.forget).clicked() {
                    self.status = Some(if super::super::vault::delete(&self.profile.base) {
                        self.key.clear();
                        self.reset_connection();
                        Ok(t.forgotten.clone())
                    } else {
                        Err(t.vault_error.clone())
                    });
                }
            }
        });
    }
}

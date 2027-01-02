//! Provider cards and the editable connection form.
use super::{path, save_file, Assistant, Profile};
use crate::{
    config,
    ui::{
        rgb,
        widgets::{assistant::status, icon_button},
    },
};
use egui::{RichText, ScrollArea, TextEdit, Ui};

fn caption(ui: &mut Ui, label: &str) -> egui::Response {
    let m = config::assistant();
    ui.label(
        RichText::new(label)
            .size(m.caption_font)
            .color(rgb(config::theme().colors.text_dim)),
    )
}

fn card(ui: &mut Ui, active: bool, body: impl FnOnce(&mut Ui)) {
    let m = config::assistant();
    let c = &config::theme().colors;
    egui::Frame::none()
        .inner_margin(m.inset)
        .rounding(m.chip_radius)
        .fill(rgb(c.panel_dark))
        .stroke(egui::Stroke::new(
            1.,
            rgb(if active { c.accent } else { c.divider }),
        ))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = m.field_gap;
            body(ui)
        });
    ui.add_space(m.gap);
}
impl Assistant {
    pub(in crate::panels::assistant) fn provider_page(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let c = &config::theme().colors;
        let mut scroll = ScrollArea::vertical();
        if std::mem::take(&mut self.settings.scroll_top) {
            scroll = scroll.vertical_scroll_offset(0.);
        }
        scroll
            .id_salt("providers")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(
                            egui::Button::new(&t.back)
                                .rounding(m.corner)
                                .fill(rgb(c.panel_alt)),
                        )
                        .clicked()
                    {
                        self.settings.open = false;
                        self.settings.visible = false;
                    }
                    ui.label(RichText::new(&t.providers).size(m.greeting_font).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if icon_button(ui, "refresh", m.tool_size, &t.discover).clicked() {
                            self.fetch_models(ui.ctx().clone())
                        }
                    });
                });
                ui.add_space(m.header_inset);
                card(ui, true, |ui| {
                    ui.horizontal(|ui| {
                        status(ui, !self.provider.model.trim().is_empty());
                        let name = if self.settings.name.is_empty() {
                            &t.add_endpoint
                        } else {
                            &self.settings.name
                        };
                        ui.add(
                            egui::Label::new(RichText::new(name).size(m.chip_font).strong())
                                .truncate(),
                        )
                        .on_hover_text(&t.active);
                    });
                    self.connection_form(ui);
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&t.compatible).size(m.chip_font).strong());
                    if ui
                        .add(
                            egui::Button::new(RichText::new(&t.blank).color(rgb(c.selection_text)))
                                .fill(rgb(c.accent))
                                .rounding(m.corner),
                        )
                        .clicked()
                    {
                        self.select_provider(Profile::default());
                        self.settings.scroll_top = true;
                        ui.ctx().request_repaint();
                    }
                });
                self.provider_cards(ui);
                ui.small(&t.settings_hint);
            });
    }
    fn provider_cards(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let mut selected = None;
        let mut remove = None;
        let saved = self
            .settings
            .profiles
            .as_ref()
            .map(|p| p.items.as_slice())
            .unwrap_or_default();
        for (index, p) in saved.iter().enumerate() {
            ui.push_id(index, |ui| {
                card(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        if self.settings.confirm == Some(index) {
                            if ui.small_button(&t.confirm).clicked() {
                                remove = Some(index)
                            }
                            if icon_button(ui, "x", m.tool_size, &t.cancel).clicked() {
                                self.settings.confirm = None;
                            }
                        } else if icon_button(ui, "trash", m.tool_size, &t.remove_provider)
                            .clicked()
                        {
                            self.settings.confirm = Some(index);
                        }
                        if ui
                            .add(
                                egui::Button::new(&p.name)
                                    .frame(false)
                                    .selected(self.settings.identity.as_ref() == Some(&p.name))
                                    .truncate(),
                            )
                            .on_hover_text(&p.base)
                            .clicked()
                        {
                            selected = Some(p.clone());
                        }
                    });
                    caption(
                        ui,
                        if p.model.is_empty() {
                            &t.not_configured
                        } else {
                            &p.model
                        },
                    );
                })
            });
        }
        for [name, base] in &m.presets {
            if saved.iter().any(|p| p.name == *name) {
                continue;
            }
            card(ui, false, |ui| {
                if ui
                    .add_sized(
                        [ui.available_width(), m.tool_size],
                        egui::Button::new(RichText::new(name).size(m.chip_font)).frame(false),
                    )
                    .clicked()
                {
                    selected = Some(Profile {
                        name: name.clone(),
                        base: base.clone(),
                        ..Default::default()
                    });
                }
                caption(ui, base);
            });
        }
        if selected.is_some() {
            self.settings.scroll_top = true;
            ui.ctx().request_repaint();
        }
        if let Some(index) = remove {
            let mut profiles = self.settings.profiles.clone().unwrap_or_default();
            let deleted = profiles.items.remove(index);
            profiles.active = profiles
                .active
                .saturating_sub(usize::from(index < profiles.active))
                .min(profiles.items.len().saturating_sub(1));
            if save_file(path(), &profiles).is_ok() {
                if self.settings.identity.as_ref() == Some(&deleted.name) {
                    selected = Some(
                        profiles
                            .items
                            .get(profiles.active)
                            .cloned()
                            .unwrap_or_default(),
                    );
                }
                self.settings.profiles = Some(profiles);
            } else {
                self.settings.status = Some(Err(t.unsaved.clone()));
            }
            self.settings.confirm = None;
        }
        if let Some(profile) = selected {
            self.select_provider(profile);
        }
    }

    fn connection_form(&mut self, ui: &mut Ui) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        caption(ui, &t.profile_name);
        ui.add(
            TextEdit::singleline(&mut self.settings.name)
                .hint_text(&t.custom)
                .desired_width(f32::INFINITY),
        );
        caption(ui, &t.address);
        let mut address = self.provider.base.clone();
        if ui
            .add(
                TextEdit::singleline(&mut address)
                    .hint_text(&t.base)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.change_endpoint(address);
        }
        caption(ui, &t.key_title).on_hover_text(&t.key);
        let changed = ui
            .horizontal(|ui| {
                let size = m.tool_size;
                let input = ui.add_sized(
                    [
                        (ui.available_width() - size - ui.spacing().item_spacing.x).max(1.),
                        size,
                    ],
                    TextEdit::singleline(&mut self.provider.key)
                        .password(!self.settings.visible)
                        .hint_text(&t.key_placeholder),
                );
                let (icon, tip) = if self.settings.visible {
                    ("eye-off", &t.hide_key)
                } else {
                    ("eye", &t.show_key)
                };
                if crate::ui::widgets::icon_button(ui, icon, size, tip).clicked() {
                    self.settings.visible = !self.settings.visible;
                }
                input.changed()
            })
            .inner;
        if changed {
            self.settings.status = None;
            self.settings.fetch = None;
            self.settings.cancel = None;
            self.settings.models.clear();
        }
        ui.collapsing(&t.advanced, |ui| {
            ui.checkbox(&mut self.provider.disable_stream, &t.disable_stream);
            #[cfg(windows)]
            {
                ui.small(&t.vault);
                if ui.small_button(&t.forget).clicked() {
                    self.settings.status =
                        Some(if super::super::vault::delete(&self.provider.base) {
                            self.provider.key.clear();
                            Ok(t.forgotten.clone())
                        } else {
                            Err(t.vault_error.clone())
                        });
                }
            }
        });
        caption(ui, &t.model_title);
        if ui
            .add(
                TextEdit::singleline(&mut self.provider.model)
                    .hint_text(&t.model)
                    .desired_width(f32::INFINITY),
            )
            .changed()
        {
            self.settings.status = None;
            if self.settings.testing {
                self.settings.fetch = None;
                self.settings.cancel = None;
            }
        }
        if !self.settings.models.is_empty() {
            ui.weak(&t.auto);
            self.model_menu(ui);
        }
        ui.horizontal_wrapped(|ui| {
            if self.settings.fetch.is_some() {
                ui.spinner();
                if ui.button(&t.cancel).clicked() {
                    self.settings.fetch = None;
                    self.settings.cancel = None;
                }
            } else {
                if ui.button(&t.discover).clicked() {
                    self.fetch_models(ui.ctx().clone());
                }
                if ui
                    .button(&t.test_connection)
                    .on_hover_text(&t.test_hint)
                    .clicked()
                {
                    self.connect(ui.ctx().clone(), true);
                }
            }
        });
        let c = &config::theme().colors;
        if ui
            .add_sized(
                [ui.available_width(), m.action_height],
                egui::Button::new(
                    egui::RichText::new(&t.apply_settings).color(crate::ui::rgb(c.selection_text)),
                )
                .fill(crate::ui::rgb(c.accent))
                .rounding(m.chip_radius),
            )
            .clicked()
        {
            self.settings.visible = false;
            self.settings.status = Some(self.save_profile());
        }
        match &self.settings.status {
            Some(Ok(msg)) => {
                ui.label(msg);
            }
            Some(Err(error)) => {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            None => {}
        }
    }
}

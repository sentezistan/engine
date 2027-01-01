//! Provider profiles contain routing preferences only. Keys stay in memory or the OS vault.
use super::{
    provider::{self, Provider, Request},
    Assistant,
};
use crate::{
    config,
    settings::{load_file, save_file, RenderSettings},
};
use egui::{ComboBox, ScrollArea, TextEdit, Ui};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Default, Clone, Serialize, Deserialize)]
struct Profile {
    name: String,
    base: String,
    model: String,
    disable_stream: bool,
}

#[derive(Default, Serialize, Deserialize)]
struct Profiles {
    active: usize,
    items: Vec<Profile>,
}

fn path() -> Option<std::path::PathBuf> {
    Some(RenderSettings::path()?.with_file_name(&config::assistant().profiles_file))
}

#[derive(Default)]
pub(super) struct Settings {
    profiles: Option<Profiles>,
    pub open: bool,
    name: String,
    pub models: Vec<String>,
    fetch: Option<Receiver<Result<Vec<String>, String>>>,
    status: Option<Result<String, String>>,
    visible: bool,
    filter: String,
}

impl Assistant {
    pub(super) fn restore_provider(&mut self) {
        if self.settings.profiles.is_some() {
            return;
        }
        let profiles: Profiles = load_file(path(), None);
        let selected = profiles.items.get(profiles.active).cloned();
        self.settings.profiles = Some(profiles);
        if let Some(profile) = selected {
            self.select_provider(profile);
        }
    }

    fn select_provider(&mut self, profile: Profile) {
        self.reset_endpoint();
        self.settings.name = profile.name;
        self.provider = Provider {
            base: profile.base,
            model: profile.model,
            disable_stream: profile.disable_stream,
            ..Default::default()
        };
        self.recall_key();
    }

    /// Fills an empty key from the credential saved for this address.
    pub(super) fn recall_key(&mut self) {
        #[cfg(windows)]
        if self.provider.key.is_empty() {
            if let Some(key) = super::vault::recall(&self.provider.base) {
                self.provider.key = key;
            }
        }
    }

    fn reset_endpoint(&mut self) {
        self.provider.key.clear();
        self.settings.visible = false;
        self.settings.fetch = None;
        self.settings.status = None;
        self.settings.models.clear();
        self.settings.filter.clear();
    }

    fn save_profile(&mut self) -> Result<String, String> {
        let t = &config::ui_text().assistant;
        if provider::endpoint(&self.provider.base).is_none() {
            return Err(t.bad_provider.clone());
        }
        // Keep the address as typed; the request route is derived when sending.
        let base = self.provider.base.trim().to_string();
        let name = if self.settings.name.trim().is_empty() {
            base.clone()
        } else {
            self.settings.name.trim().to_string()
        };
        let profiles = self.settings.profiles.get_or_insert_with(Default::default);
        let index = profiles
            .items
            .iter()
            .position(|item| item.name == name)
            .unwrap_or(profiles.items.len());
        let item = Profile {
            name: name.clone(),
            base,
            model: self.provider.model.clone(),
            disable_stream: self.provider.disable_stream,
        };
        if index == profiles.items.len() {
            profiles.items.push(item)
        } else {
            profiles.items[index] = item
        }
        profiles.active = index;
        save_file(path(), profiles).map_err(|_| t.unsaved.clone())?;
        self.settings.name = name;
        #[cfg(windows)]
        if !self.provider.key.trim().is_empty()
            && !super::vault::remember(&self.provider.base, self.provider.key.trim())
        {
            return Err(t.vault_error.clone());
        }
        Ok(t.saved_settings.clone())
    }

    fn fetch_models(&mut self, ctx: egui::Context) {
        let (tx, rx) = mpsc::channel();
        let provider = self.provider.clone();
        self.settings.status = None;
        self.settings.fetch = Some(rx);
        let _ = std::thread::Builder::new().spawn(move || {
            let _ = tx.send(Request::models(&provider));
            ctx.request_repaint();
        });
    }

    pub(super) fn poll_models(&mut self) {
        let t = &config::ui_text().assistant;
        let Some(rx) = &self.settings.fetch else {
            return;
        };
        let result = match rx.try_recv() {
            Err(TryRecvError::Empty) => return,
            Err(_) => Err(t.failed.clone()),
            Ok(value) => value,
        };
        self.settings.fetch = None;
        self.settings.status = Some(result.map(|models| {
            let count = models.len();
            self.settings.models = models;
            format!("{} · {count}", t.ready)
        }));
    }

    pub(super) fn provider_page(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("‹ {}", t.back)).clicked() {
                self.settings.open = false;
                self.settings.visible = false;
            }
            ui.strong(&t.providers);
        });
        ui.separator();
        ScrollArea::vertical().id_salt("providers").show(ui, |ui| {
            ui.small(&t.settings_hint);
            ui.add_space(config::assistant().inset);
            let mut selected = None;
            let label = if self.settings.name.is_empty() {
                &t.custom
            } else {
                &self.settings.name
            };
            ComboBox::from_id_salt("profiles")
                .width(ui.available_width())
                .selected_text(label)
                .show_ui(ui, |ui| {
                    if let Some(profiles) = &self.settings.profiles {
                        for p in &profiles.items {
                            if ui
                                .selectable_label(p.name == self.settings.name, &p.name)
                                .clicked()
                            {
                                selected = Some(p.clone())
                            }
                        }
                    }
                    ui.separator();
                    for [name, base] in &config::assistant().presets {
                        if ui.selectable_label(false, name).clicked() {
                            selected = Some(Profile {
                                name: name.clone(),
                                base: base.clone(),
                                ..Default::default()
                            });
                        }
                    }
                    if ui.button(&t.blank).clicked() {
                        selected = Some(Profile::default())
                    }
                });
            if let Some(profile) = selected {
                self.select_provider(profile);
            }
            super::card(ui, |ui| {
                ui.weak(&t.profile_name);
                ui.add(
                    TextEdit::singleline(&mut self.settings.name)
                        .hint_text(&t.custom)
                        .desired_width(f32::INFINITY),
                );
                ui.weak(&t.address);
                if ui
                    .add(
                        TextEdit::singleline(&mut self.provider.base)
                            .hint_text(&t.base)
                            .desired_width(f32::INFINITY),
                    )
                    .changed()
                {
                    self.reset_endpoint();
                }
                ui.horizontal(|ui| {
                    ui.weak(&t.key_title);
                    if ui
                        .small_button(if self.settings.visible {
                            &t.hide_key
                        } else {
                            &t.show_key
                        })
                        .clicked()
                    {
                        self.settings.visible = !self.settings.visible;
                    }
                });
                if ui
                    .add(
                        TextEdit::singleline(&mut self.provider.key)
                            .password(!self.settings.visible)
                            .hint_text(&t.key)
                            .desired_width(f32::INFINITY),
                    )
                    .changed()
                {
                    self.settings.status = None;
                }
                #[cfg(windows)]
                ui.small(&t.vault);
            });
            super::card(ui, |ui| {
                ui.weak(&t.model_title);
                ui.add(
                    TextEdit::singleline(&mut self.provider.model)
                        .hint_text(&t.model)
                        .desired_width(f32::INFINITY),
                );
                if !self.settings.models.is_empty() {
                    self.model_menu(ui);
                }
                if self.settings.fetch.is_some() {
                    ui.spinner();
                } else if ui.button(&t.discover).clicked() {
                    self.fetch_models(ui.ctx().clone());
                }
            });
            if ui.button(&t.apply_settings).clicked() {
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
        });
    }

    pub(super) fn model_menu(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let label = if self.provider.model.is_empty() {
            &t.choose
        } else {
            &self.provider.model
        };
        let caption = label
            .chars()
            .take(config::assistant().selection_limit)
            .collect::<String>();
        ui.menu_button(format!("{caption} ▾"), |ui| {
            ui.set_width(config::assistant().popup_width);
            ui.add(
                TextEdit::singleline(&mut self.settings.filter)
                    .hint_text(&t.filter_models)
                    .desired_width(f32::INFINITY),
            );
            let query = self.settings.filter.to_lowercase();
            if ui.button(&t.providers).clicked() {
                self.settings.open = true;
                ui.close_menu();
            }
            ScrollArea::vertical()
                .max_height(config::assistant().preview_height)
                .show(ui, |ui| {
                    for model in &self.settings.models {
                        if !model.to_lowercase().contains(&query) {
                            continue;
                        }
                        if ui
                            .selectable_label(*model == self.provider.model, model)
                            .clicked()
                        {
                            self.provider.model = model.clone();
                            ui.close_menu();
                        }
                    }
                });
        });
    }
}

#[test]
fn profiles_never_serialize_keys() {
    let raw = toml::to_string(&Profile::default()).unwrap();
    assert!(!raw.contains("key"));
    assert_eq!(toml::from_str::<Profile>(&raw).unwrap().base, "");
}

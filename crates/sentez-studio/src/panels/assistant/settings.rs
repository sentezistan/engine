//! Provider profiles contain routing preferences only. Keys stay in memory or the OS vault.
use super::{
    provider::{self, Provider, Request},
    Assistant, Conversation,
};
use crate::{
    config,
    settings::{load_file, save_file, RenderSettings},
};
use egui::{ScrollArea, TextEdit, Ui};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{self, Receiver, TryRecvError};

#[derive(Default, Clone, Serialize, Deserialize)]
struct Profile {
    name: String,
    base: String,
    model: String,
    disable_stream: bool,
}

#[derive(Default, Clone, Serialize, Deserialize)]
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
    confirm: Option<usize>,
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
        self.change_endpoint(profile.base);
        self.settings.name = profile.name;
        self.provider.model = profile.model;
        self.provider.disable_stream = profile.disable_stream;
        self.settings.visible = false;
        self.settings.confirm = None;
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

    pub(super) fn change_endpoint(&mut self, base: String) {
        let old = provider::endpoint(&self.provider.base);
        let next = provider::endpoint(&base);
        self.provider.base = base;
        if old == next {
            return;
        }
        self.stop();
        if let Some(origin) = old {
            if !self.history.is_empty() || !self.chats.is_empty() || !self.prompt.is_empty() {
                self.conversations.insert(
                    origin,
                    Conversation {
                        history: std::mem::take(&mut self.history),
                        chats: std::mem::take(&mut self.chats),
                        draft: std::mem::take(&mut self.prompt),
                    },
                );
            }
        }
        if let Some(saved) = next.and_then(|origin| self.conversations.remove(&origin)) {
            self.history = saved.history;
            self.chats = saved.chats;
            if self.prompt.is_empty() {
                self.prompt = saved.draft;
            }
        }
        self.proposal = None;
        self.diffs.clear();
        self.error = None;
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
        let mut profiles = self.settings.profiles.clone().unwrap_or_default();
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
        save_file(path(), &profiles).map_err(|_| t.unsaved.clone())?;
        self.settings.profiles = Some(profiles);
        self.settings.name = name;
        self.settings.confirm = None;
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
        self.recall_key();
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

    fn profile_list(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        ui.horizontal_wrapped(|ui| {
            ui.strong(&t.compatible);
            if ui.button(&t.blank).clicked() {
                self.select_provider(Profile::default());
            }
        });
        ui.horizontal_wrapped(|ui| {
            for [name, base] in &m.presets {
                if ui
                    .selectable_label(self.settings.name == *name, name)
                    .clicked()
                {
                    let saved = self
                        .settings
                        .profiles
                        .as_ref()
                        .and_then(|p| p.items.iter().find(|p| p.name == *name))
                        .cloned();
                    self.select_provider(saved.unwrap_or_else(|| Profile {
                        name: name.clone(),
                        base: base.clone(),
                        ..Default::default()
                    }));
                }
            }
        });
        let mut selected = None;
        let mut remove = None;
        if let Some(profiles) = &self.settings.profiles {
            for (index, p) in profiles.items.iter().enumerate() {
                ui.push_id(index, |ui| {
                    ui.horizontal(|ui| {
                        if self.settings.confirm == Some(index) {
                            if ui.small_button(&t.confirm).clicked() {
                                remove = Some(index);
                            }
                            if ui.small_button("×").clicked() {
                                self.settings.confirm = None;
                            }
                        } else if crate::ui::widgets::icon_button(
                            ui,
                            "trash",
                            m.tool_size,
                            &t.remove_provider,
                        )
                        .clicked()
                        {
                            self.settings.confirm = Some(index);
                        }
                        if ui
                            .add(
                                egui::Button::new(&p.name)
                                    .selected(self.settings.name == p.name)
                                    .truncate(),
                            )
                            .on_hover_text(&p.base)
                            .clicked()
                        {
                            selected = Some(p.clone());
                        }
                    });
                });
            }
        }
        if let Some(index) = remove {
            let mut profiles = self.settings.profiles.clone().unwrap_or_default();
            let deleted = profiles.items.remove(index);
            profiles.active = profiles
                .active
                .saturating_sub(usize::from(index < profiles.active))
                .min(profiles.items.len().saturating_sub(1));
            if save_file(path(), &profiles).is_ok() {
                if self.settings.name == deleted.name {
                    selected = Some(Profile::default());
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

    pub(super) fn provider_page(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        ui.horizontal_wrapped(|ui| {
            if ui.button(format!("‹ {}", t.back)).clicked() {
                self.settings.open = false;
                self.settings.visible = false;
            }
            ui.strong(&t.providers);
            if crate::ui::widgets::icon_button(
                ui,
                "refresh",
                config::assistant().tool_size,
                &t.discover,
            )
            .clicked()
            {
                self.fetch_models(ui.ctx().clone());
            }
        });
        ui.separator();
        ScrollArea::vertical().id_salt("providers").show(ui, |ui| {
            ui.small(&t.settings_hint);
            ui.add_space(config::assistant().inset);
            self.profile_list(ui);
            super::card(ui, |ui| {
                ui.weak(&t.profile_name);
                ui.add(
                    TextEdit::singleline(&mut self.settings.name)
                        .hint_text(&t.custom)
                        .desired_width(f32::INFINITY),
                );
                ui.weak(&t.address);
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
                    self.settings.fetch = None;
                    self.settings.models.clear();
                }
                #[cfg(windows)]
                {
                    ui.small(&t.vault);
                    if ui.small_button(&t.forget).clicked() {
                        self.settings.status = Some(if super::vault::delete(&self.provider.base) {
                            self.provider.key.clear();
                            Ok(t.forgotten.clone())
                        } else {
                            Err(t.vault_error.clone())
                        });
                    }
                }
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
        let m = config::assistant();
        let font = egui::TextStyle::Button.resolve(ui.style());
        let available = (ui.available_width() - m.tool_size).max(m.tool_size);
        let mut caption = String::new();
        for ch in label.chars().take(m.selection_limit) {
            caption.push(ch);
            if ui
                .painter()
                .layout_no_wrap(caption.clone(), font.clone(), ui.visuals().text_color())
                .size()
                .x
                > available
            {
                caption.pop();
                caption.push('…');
                break;
            }
        }
        ui.menu_button(format!("{caption} ▾"), |ui| {
            ui.set_width(config::assistant().popup_width);
            ui.add(
                TextEdit::singleline(&mut self.settings.filter)
                    .hint_text(&t.filter_models)
                    .desired_width(f32::INFINITY),
            );
            let query = self.settings.filter.to_lowercase();
            if !self.settings.open && ui.button(&t.providers).clicked() {
                self.settings.open = true;
                ui.close_menu();
            }
            if !self.provider.base.is_empty()
                && self.settings.fetch.is_none()
                && ui.button(&t.discover).clicked()
            {
                self.fetch_models(ui.ctx().clone());
            }
            if self.settings.fetch.is_some() {
                ui.spinner();
            }
            if let Some(Err(error)) = &self.settings.status {
                ui.colored_label(ui.visuals().error_fg_color, error);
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

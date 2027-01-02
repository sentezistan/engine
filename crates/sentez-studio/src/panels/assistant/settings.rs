//! Provider profiles contain routing preferences only. Keys stay in memory or the OS vault.
use super::{
    provider::{self, Request},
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
    pub(super) fetch: Option<Receiver<Result<Vec<String>, String>>>,
    pub(super) status: Option<Result<String, String>>,
    pub(super) visible: bool,
    testing: bool,
    cancel: Option<super::transport::Cancel>,
    pub(super) filter: String,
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
        self.save_chat();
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
        } else {
            self.load_chat();
        }
        self.editing = None;
        self.proposal = None;
        self.diffs.clear();
        self.error = None;
        self.provider.key.clear();
        self.settings.visible = false;
        self.settings.fetch = None;
        self.settings.cancel = None;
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

    pub(super) fn fetch_models(&mut self, ctx: egui::Context) {
        self.connect(ctx, false)
    }
    fn connect(&mut self, ctx: egui::Context, testing: bool) {
        if self.settings.fetch.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.recall_key();
        let mut provider = self.provider.clone();
        self.settings.cancel = Some(provider.transport.guard());
        self.settings.testing = testing;
        self.settings.status = None;
        self.settings.fetch = Some(rx);
        if std::thread::Builder::new()
            .spawn(move || {
                let result=if testing{
provider.disable_stream=true;
let prompt=serde_json::json!({"role":"user","content":config::ui_text().assistant.test_prompt});
provider.request(&[prompt]).and_then(|r|r.complete(|_|{})).map(|_|Vec::new())
}else{Request::models(&provider)};
let _=tx.send(result);
                ctx.request_repaint();
            })
            .is_err()
        {
            self.settings.fetch = None;self.settings.cancel=None;
            self.settings.status = Some(Err(config::ui_text().assistant.failed.clone()));
        }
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
        self.settings.cancel = None;
        self.settings.status = Some(result.map(|models| {
            if self.settings.testing {
                return t.connected.clone();
            }
            let count = models.len();
            if self.provider.model.trim().is_empty() && models.len() == 1 {
                self.provider.model.clone_from(&models[0]);
            }
            self.settings.models = models;
            format!("{} · {count}", t.ready)
        }));
    }

    fn profile_list(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(&t.compatible)
                    .size(m.chip_font)
                    .strong(),
            );
            let c = &config::theme().colors;
            if ui
                .add(
                    egui::Button::new(
                        egui::RichText::new(&t.blank).color(crate::ui::rgb(c.selection_text)),
                    )
                    .fill(crate::ui::rgb(c.accent))
                    .rounding(m.corner),
                )
                .clicked()
            {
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
            let m = config::assistant();
            let c = &config::theme().colors;
            if ui
                .add(
                    egui::Button::new(&t.back)
                        .rounding(m.corner)
                        .fill(crate::ui::rgb(c.panel_alt)),
                )
                .clicked()
            {
                self.settings.open = false;
                self.settings.visible = false;
            }
            ui.label(
                egui::RichText::new(&t.providers)
                    .strong()
                    .size(m.greeting_font),
            );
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
        ui.add_space(config::assistant().header_inset);
        ScrollArea::vertical()
            .id_salt("providers")
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let m = config::assistant();
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing.y = m.corner / 2.;
                ui.small(&t.settings_hint);
                ui.add_space(config::assistant().inset);
                self.profile_list(ui);
                ui.add_space(m.gap);
                ui.horizontal(|ui| {
                    crate::ui::widgets::assistant::status(ui, !self.provider.model.is_empty());
                    ui.strong(if self.settings.name.is_empty() {
                        &t.add_endpoint
                    } else {
                        &t.active
                    });
                });
                super::card(ui, |ui| {
                    ui.strong(&t.advanced);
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
                    ui.weak(&t.key_title).on_hover_text(&t.key);
                    let changed = ui
                        .horizontal(|ui| {
                            let size = m.tool_size;
                            let input = ui.add_sized(
                                [
                                    (ui.available_width() - size - ui.spacing().item_spacing.x)
                                        .max(1.),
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
                    #[cfg(windows)]
                    {
                        ui.small(&t.vault);
                        if ui.small_button(&t.forget).clicked() {
                            self.settings.status =
                                Some(if super::vault::delete(&self.provider.base) {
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
                });
                let c = &config::theme().colors;
                if ui
                    .add_sized(
                        [ui.available_width(), m.action_height],
                        egui::Button::new(
                            egui::RichText::new(&t.apply_settings)
                                .color(crate::ui::rgb(c.selection_text)),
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
            });
    }

    pub(super) fn select_model(&mut self, model: String) {
        self.provider.model.clone_from(&model);
        if self.settings.open {
            return;
        }
        let Some(profiles) = &self.settings.profiles else {
            return;
        };
        let mut updated = profiles.clone();
        let Some(index) = updated.items.iter().position(|p| {
            p.name == self.settings.name
                && provider::endpoint(&p.base) == provider::endpoint(&self.provider.base)
        }) else {
            return;
        };
        updated.items[index].model = model;
        updated.active = index;
        if save_file(path(), &updated).is_ok() {
            self.settings.profiles = Some(updated)
        } else {
            self.error = Some(config::ui_text().assistant.unsaved.clone());
        }
    }
}

#[test]
fn profiles_never_serialize_keys() {
    let raw = toml::to_string(&Profile::default()).unwrap();
    assert!(!raw.contains("key"));
    assert_eq!(toml::from_str::<Profile>(&raw).unwrap().base, "");
}

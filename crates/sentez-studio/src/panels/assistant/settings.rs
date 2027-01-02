//! Provider profiles contain routing preferences only. Keys stay in memory or the OS vault.
use super::{
    provider::{self, Request},
    Assistant, Conversation,
};
use crate::{
    config,
    settings::{load_file, save_file, RenderSettings},
};
use serde::{Deserialize, Serialize};
use std::sync::mpsc::{self, Receiver, TryRecvError};

mod page;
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
    identity: Option<String>,
    pub models: Vec<String>,
    pub(super) fetch: Option<Receiver<Result<Vec<String>, String>>>,
    pub(super) status: Option<Result<String, String>>,
    pub(super) visible: bool,
    scroll_top: bool,
    testing: bool,
    cancel: Option<super::transport::Cancel>,
    pub(super) filter: String,
    confirm: Option<usize>,
}

impl Settings {
    pub(super) fn configured(&self, base: &str) -> bool {
        self.profiles.as_ref().is_some_and(|profiles| {
            profiles
                .items
                .iter()
                .any(|p| Some(&p.name) == self.identity.as_ref() && p.base == base)
        })
    }
    pub(super) fn label(&self) -> &str {
        &self.name
    }
    pub(super) fn snapshot(&mut self, open: bool) {
        self.profiles = Some(Profiles::default());
        self.open = open;
    }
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
        self.settings.identity = self
            .settings
            .profiles
            .as_ref()
            .and_then(|p| p.items.iter().find(|item| item.name == profile.name))
            .map(|item| item.name.clone());
        self.settings.name = profile.name;
        self.settings.status = None;
        self.settings.fetch = None;
        self.settings.cancel = None;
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
            .position(|item| Some(&item.name) == self.settings.identity.as_ref())
            .unwrap_or(profiles.items.len());
        if profiles
            .items
            .iter()
            .enumerate()
            .any(|(i, p)| i != index && p.name == name)
        {
            return Err(t.duplicate_profile.clone());
        }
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
        self.settings.identity = Some(name.clone());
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

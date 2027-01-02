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

mod cards;
mod page;
use super::protocol::Protocol;
use cards::Card;
#[derive(Default, Clone, Serialize, Deserialize)]
struct Profile {
    #[serde(default)]
    protocol: Protocol,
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
    cards: Vec<Card>,
    snapshot: bool,
    cancel: Option<super::transport::Cancel>,
    pub(super) filter: String,
}

impl Settings {
    pub(super) fn model_groups(&self) -> impl Iterator<Item = (&str, &str, &[String])> {
        self.cards.iter().filter_map(|card| {
            let name = card.saved.as_deref()?;
            if card.dirty || self.identity.as_deref() == Some(name) {
                return None;
            }
            Some((name, card.profile.model.as_str(), card.models.as_slice()))
        })
    }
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
        self.snapshot = true;
        self.profiles = Some(Profiles::default());
        self.cards = cards::initial(&Profiles::default());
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
        self.settings.cards = cards::initial(&profiles);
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
        self.provider.protocol = profile.protocol;
        self.provider.model = profile.model;
        self.provider.disable_stream = profile.disable_stream;
        self.settings.models.clear();
        if let Some(card) = self
            .settings
            .cards
            .iter()
            .find(|c| c.saved.as_deref() == Some(self.settings.name.as_str()))
        {
            self.provider.key.clone_from(&card.key);
            self.settings.models.clone_from(&card.models);
        }
        if !self.settings.snapshot {
            self.recall_key();
        }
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
        self.usage = None;
        self.files = Default::default();
        if let Some(origin) = old {
            if !self.history.turns.is_empty() || !self.chats.is_empty() || !self.prompt.is_empty() {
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
        self.picker = Default::default();
        self.editing = None;
        self.proposal = None;
        self.diffs.clear();
        self.error = None;
        self.provider.key.clear();

        self.settings.fetch = None;
        self.settings.cancel = None;
        self.settings.status = None;
        self.settings.models.clear();
        self.settings.filter.clear();
    }

    pub(super) fn fetch_models(&mut self, ctx: egui::Context) {
        if self.settings.fetch.is_some() {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.recall_key();
        let mut provider = self.provider.clone();
        self.settings.cancel = Some(provider.transport.guard());

        self.settings.status = None;
        self.settings.fetch = Some(rx);
        if std::thread::Builder::new()
            .spawn(move || {
                let _ = tx.send(Request::models(&provider));
                ctx.request_repaint();
            })
            .is_err()
        {
            self.settings.fetch = None;
            self.settings.cancel = None;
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
        self.settings.status =
            Some(result.map(|models| {
                let count = models.len();
                if self.provider.model.trim().is_empty() && models.len() == 1 {
                    self.provider.model.clone_from(&models[0]);
                }
                if let Some(card) = self.settings.cards.iter_mut().find(|c| {
                    c.saved.as_ref() == self.settings.identity.as_ref() && c.saved.is_some()
                }) {
                    if !card.dirty {
                        card.models.clone_from(&models);
                        card.profile.model.clone_from(&self.provider.model);
                    }
                }
                self.settings.models = models;
                format!("{} · {count}", t.ready)
            }));
    }

    pub(super) fn switch_model(&mut self, name: &str, model: String) {
        if self.pending.is_some() || self.proposal.is_some() {
            self.error = Some(config::ui_text().assistant.review_pending.clone());
            return;
        }
        if self.settings.label() != name {
            let Some(profile) = self
                .settings
                .profiles
                .as_ref()
                .and_then(|p| p.items.iter().find(|p| p.name == name))
                .cloned()
            else {
                return;
            };
            self.select_provider(profile);
        }
        self.select_model(model);
    }
    fn select_model(&mut self, model: String) {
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
        if let Some(card) = self
            .settings
            .cards
            .iter_mut()
            .find(|c| c.saved.as_ref() == Some(&updated.items[index].name))
        {
            card.profile.model.clone_from(&model);
        }
        updated.items[index].model = model;
        updated.active = index;
        if self.settings.snapshot || save_file(path(), &updated).is_ok() {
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

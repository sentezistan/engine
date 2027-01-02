//! Each provider owns its draft, catalog and in-flight work. Persist routing only.
use super::{path, provider, save_file, Assistant, Profile, Profiles, Request, Settings};
use crate::config;
use std::sync::mpsc::{self, Receiver, TryRecvError};

struct Pending {
    reply: Receiver<Result<Vec<String>, String>>,
    testing: bool,
    _cancel: super::super::transport::Cancel,
}

#[derive(Default)]
pub(super) struct Card {
    pub profile: Profile,
    pub saved: Option<String>,
    pub builtin: bool,
    pub key: String,
    pub visible: bool,
    pub models: Vec<String>,
    pub status: Option<Result<String, String>>,
    pub dirty: bool,
    pub confirm: bool,
    pub focus: bool,
    pub show: bool,
    pending: Option<Pending>,
}

pub(super) fn initial(profiles: &Profiles) -> Vec<Card> {
    let mut cards = Vec::new();
    for (name, base, protocol) in &config::assistant().native_providers {
        let saved = profiles.items.iter().find(|p| p.name == *name);
        let profile = saved.cloned().unwrap_or_else(|| Profile {
            name: name.clone(),
            base: base.clone(),
            protocol: *protocol,
            ..Default::default()
        });
        cards.push(Card {
            profile,
            saved: saved.map(|p| p.name.clone()),
            builtin: true,
            ..Default::default()
        });
    }
    for p in &profiles.items {
        if cards.iter().any(|card| card.profile.name == p.name) {
            continue;
        }
        cards.push(Card {
            profile: p.clone(),
            saved: Some(p.name.clone()),
            ..Default::default()
        });
    }
    #[cfg(windows)]
    for card in &mut cards {
        if card.saved.is_some() {
            card.key = super::super::vault::recall(&card.profile.base).unwrap_or_default();
        }
    }
    cards
}

impl Card {
    pub fn custom(profile: Profile) -> Self {
        Self {
            focus: profile.name.is_empty(),
            profile,
            show: true,
            ..Default::default()
        }
    }
    pub fn reset_connection(&mut self) {
        self.pending = None;
        self.models.clear();
        self.status = None;
        self.dirty = true;
    }
    pub fn address(&mut self, base: String) {
        if provider::endpoint(&base) != provider::endpoint(&self.profile.base)
            || provider::endpoint(&base).is_none()
        {
            self.reset_connection();
            self.visible = false;
            self.key.clear();
        }
        self.profile.base = base;
        self.dirty = true;
    }
    pub fn busy(&self) -> bool {
        self.pending.is_some()
    }
    pub fn cancel(&mut self) {
        self.pending = None;
    }
    pub fn start(&mut self, ctx: egui::Context, testing: bool) {
        if self.busy() {
            return;
        }
        let mut provider = provider::Provider {
            base: self.profile.base.clone(),
            model: self.profile.model.clone(),
            key: self.key.clone(),
            protocol: self.profile.protocol,
            disable_stream: true,
            ..Default::default()
        };
        let (tx, reply) = mpsc::channel();
        let cancel = provider.transport.guard();
        self.status = None;
        let worker = std::thread::Builder::new().spawn(move || {
            let result = if testing {
                let prompt = &config::ui_text().assistant.test_prompt;
                let message = serde_json::json!({"role":"user","content":prompt});
                provider
                    .request(&[message])
                    .and_then(|request| request.complete(|_| {}))
                    .map(|_| Vec::new())
            } else {
                Request::models(&provider)
            };
            let _ = tx.send(result);
            ctx.request_repaint();
        });
        if worker.is_ok() {
            self.pending = Some(Pending {
                reply,
                testing,
                _cancel: cancel,
            })
        } else {
            self.status = Some(Err(config::ui_text().assistant.failed.clone()))
        }
    }
    pub fn poll(&mut self) -> bool {
        let Some(job) = &self.pending else {
            return false;
        };
        let t = &config::ui_text().assistant;
        let result = match job.reply.try_recv() {
            Err(TryRecvError::Empty) => return false,
            Err(_) => Err(t.failed.clone()),
            Ok(result) => result,
        };
        let testing = job.testing;
        self.pending = None;
        let refreshed = !testing && result.is_ok();
        self.status = Some(result.map(|models| {
            if testing {
                return t.connected.clone();
            }
            if self.profile.model.is_empty() && models.len() == 1 {
                self.profile.model.clone_from(&models[0]);
                self.dirty = true;
            }
            self.models = models;
            format!("{} · {}", t.ready, self.models.len())
        }));
        refreshed
    }
}

impl Settings {
    pub(in crate::panels::assistant) fn hide_keys(&mut self) {
        for card in &mut self.cards {
            card.visible = false;
        }
    }
}

impl Assistant {
    pub(super) fn commit_card(&mut self, index: usize, activate: bool) -> Result<String, String> {
        let t = &config::ui_text().assistant;
        let card = &self.settings.cards[index];
        let mut profile = card.profile.clone();
        profile.base = profile.base.trim().to_owned();
        profile.name = profile.name.trim().to_owned();
        profile.model = profile.model.trim().to_owned();
        if provider::endpoint(&profile.base).is_none() {
            return Err(t.bad_provider.clone());
        }
        if profile.name.is_empty() {
            profile.name.clone_from(&profile.base)
        }
        if self.settings.cards.iter().enumerate().any(|(i, c)| {
            i != index
                && (c.profile.name == profile.name || c.saved.as_ref() == Some(&profile.name))
        }) {
            return Err(t.duplicate_profile.clone());
        }
        let mut profiles = self.settings.profiles.clone().unwrap_or_default();
        let pos = profiles
            .items
            .iter()
            .position(|p| Some(&p.name) == card.saved.as_ref())
            .unwrap_or(profiles.items.len());
        let select = activate || profiles.items.is_empty() || profiles.active == pos;
        if select && (self.pending.is_some() || self.proposal.is_some()) {
            return Err(t.review_pending.clone());
        }
        if pos == profiles.items.len() {
            profiles.items.push(profile.clone())
        } else {
            profiles.items[pos] = profile.clone()
        }
        if select {
            profiles.active = pos
        }
        if !self.settings.snapshot {
            save_file(path(), &profiles).map_err(|_| t.unsaved.clone())?;
        }
        self.settings.profiles = Some(profiles);
        let card = &mut self.settings.cards[index];
        card.saved = Some(profile.name.clone());
        card.profile = profile.clone();
        card.dirty = false;
        #[cfg(windows)]
        let vault_error = !self.settings.snapshot
            && !card.key.trim().is_empty()
            && !super::super::vault::remember(&profile.base, card.key.trim());
        if select {
            self.select_provider(profile)
        }
        #[cfg(windows)]
        if vault_error {
            return Err(t.vault_error.clone());
        }
        Ok(if activate {
            t.saved_settings.clone()
        } else {
            t.changes_saved.clone()
        })
    }
    pub(super) fn remove_card(&mut self, index: usize) -> Result<(), String> {
        let t = &config::ui_text().assistant;
        if self.pending.is_some() || self.proposal.is_some() {
            return Err(t.review_pending.clone());
        }
        let mut profiles = self.settings.profiles.clone().unwrap_or_default();
        let card = &self.settings.cards[index];
        if let Some(pos) = profiles
            .items
            .iter()
            .position(|p| Some(&p.name) == card.saved.as_ref())
        {
            let active = pos == profiles.active;
            profiles.items.remove(pos);
            profiles.active = profiles
                .active
                .saturating_sub(usize::from(pos < profiles.active))
                .min(profiles.items.len().saturating_sub(1));
            if !self.settings.snapshot {
                save_file(path(), &profiles).map_err(|_| t.unsaved.clone())?;
            }
            let next = profiles
                .items
                .get(profiles.active)
                .cloned()
                .unwrap_or_default();
            self.settings.profiles = Some(profiles);
            if active {
                self.select_provider(next);
            }
        }
        self.settings.cards.remove(index);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profiles_have_separate_drafts_and_keep_old_chat_settings() {
        let legacy: Profile = toml::from_str(
            "name='Demo'\nbase='https://example.org/v1'\nmodel='abc'\ndisable_stream=false",
        )
        .unwrap();
        assert_eq!(legacy.protocol, super::super::Protocol::Chat);
        let mut chat = Assistant::default();
        chat.snapshot(true);
        chat.settings.cards.push(Card {
            profile: legacy,
            key: "secret".into(),
            ..Default::default()
        });
        let index = chat.settings.cards.len() - 1;
        chat.commit_card(index, true).unwrap();
        chat.settings.cards[index].address("https://another.example/v1".into());
        assert!(chat.settings.cards[index].key.is_empty());
        assert_eq!(chat.provider.base, "https://example.org/v1");
        assert!(!toml::to_string(&chat.settings.profiles.unwrap())
            .unwrap()
            .contains("secret"));
    }
}

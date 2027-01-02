//! Local transcripts only. Never persist provider credentials, tool payloads or pending edits.
use super::{provider, Assistant};
use crate::{config, settings::RenderSettings};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

type Activity = Vec<Vec<super::activity::Entry>>;
type Turns = Vec<(String, String)>;

#[derive(Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(from = "StoredHistory")]
pub(super) struct History {
    pub title: String,
    pub turns: Turns,
    pub activity: Activity,
    pub outline: Option<super::outline::Outline>,
    #[serde(skip)]
    draft: String,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum StoredHistory {
    Named {
        title: String,
        turns: Turns,
        #[serde(default)]
        activity: Activity,
        outline: Option<super::outline::Outline>,
    },
    Legacy(Turns),
}

impl From<StoredHistory> for History {
    fn from(stored: StoredHistory) -> Self {
        match stored {
            StoredHistory::Named {
                title,
                turns,
                outline,
                activity,
            } => Self {
                title,
                turns,
                outline,
                activity,
                ..Default::default()
            },
            StoredHistory::Legacy(turns) => Self {
                turns,
                ..Default::default()
            },
        }
    }
}

impl History {
    pub fn append(&mut self, turn: (String, String), steps: Vec<super::activity::Entry>) {
        self.activity.resize_with(self.turns.len(), Vec::new);
        if self.turns.len() >= config::assistant().archive_limit {
            self.turns.remove(0);
            self.activity.remove(0);
        }
        self.turns.push(turn);
        self.activity.push(steps);
    }

    pub fn name(&self) -> &str {
        if !self.title.is_empty() {
            return &self.title;
        }
        self.turns
            .first()
            .and_then(|(user, _)| user.trim().lines().next())
            .unwrap_or(&config::ui_text().assistant.clear)
    }
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Archive<T = History, C = Vec<History>> {
    project: PathBuf,
    endpoint: String,
    history: T,
    chats: C,
}

fn path(project: &Path, endpoint: &str) -> Option<PathBuf> {
    let mut hash = DefaultHasher::new();
    (project, endpoint).hash(&mut hash);
    Some(
        RenderSettings::path()?
            .with_file_name(&config::assistant().history_folder)
            .join(format!("{:x}", hash.finish())),
    )
}

impl Assistant {
    pub(super) fn load_chat(&mut self) {
        let Some((project, endpoint)) = self
            .project
            .as_ref()
            .zip(provider::endpoint(&self.provider.base))
        else {
            return;
        };
        let Some(file) = path(project, &endpoint) else {
            return;
        };
        let Ok(input) = std::fs::File::open(file) else {
            return;
        };
        let Ok(mut data) = serde_json::from_reader::<_, Archive>(std::io::BufReader::new(input))
        else {
            return;
        };
        if data.project != *project || data.endpoint != endpoint {
            return;
        }
        data.chats.retain(|chat| !chat.turns.is_empty());
        data.chats.truncate(config::assistant().history_count);
        self.history = data.history;
        self.chats = data.chats;
    }
    pub(super) fn save_chat(&mut self) {
        if !std::mem::take(&mut self.changed) {
            return;
        }
        let Some((project, endpoint)) = self
            .project
            .as_ref()
            .zip(provider::endpoint(&self.provider.base))
        else {
            return;
        };
        let write = || -> Option<()> {
            let file = path(project, &endpoint)?;
            let dir = file.parent()?;
            std::fs::create_dir_all(dir).ok()?;
            let mut tmp = tempfile::NamedTempFile::new_in(dir).ok()?;
            let data = Archive {
                project: project.clone(),
                endpoint,
                history: &self.history,
                chats: &self.chats,
            };
            serde_json::to_writer(&mut tmp, &data).ok()?;
            tmp.persist(file).ok()?;
            Some(())
        };
        if write().is_none() {
            self.error = Some(config::ui_text().assistant.save_error.clone())
        }
    }
    pub(super) fn new_chat(&mut self) {
        self.changed = true;
        if !self.history.turns.is_empty() {
            self.history.draft = std::mem::take(&mut self.prompt);
            self.chats.insert(0, std::mem::take(&mut self.history));
            self.chats.truncate(config::assistant().history_count);
        }
        self.clear();
    }

    pub(super) fn open_chat(&mut self, index: usize) {
        let mut chat = self.chats.remove(index);
        self.new_chat();
        self.prompt = std::mem::take(&mut chat.draft);
        self.history = chat;
    }

    pub(super) fn remove_chat(&mut self, index: Option<usize>) {
        if let Some(i) = index {
            self.chats.remove(i);
        } else {
            self.clear();
            if !self.chats.is_empty() {
                self.open_chat(0);
            }
        }
        self.changed = true;
    }

    pub(super) fn branch(&mut self, index: usize) {
        let history = self.history.turns[..index].to_vec();
        let activity = self.history.activity.iter().take(index).cloned().collect();
        let prompt = self.history.turns[index].0.clone();
        self.new_chat();
        self.history.turns = history;
        self.history.activity = activity;
        self.prompt = prompt;
    }
}
#[test]
fn archive_does_not_store_provider_configuration() {
    let archive: Archive = Archive {
        history: History {
            turns: vec![("prompt".into(), "answer".into())],
            ..Default::default()
        },
        ..Default::default()
    };
    let raw = serde_json::to_value(&archive).unwrap();
    assert!(raw.get("key").is_none());
    let loaded: Archive = serde_json::from_value(raw).unwrap();
    assert_eq!(loaded.history, archive.history);
}

#[test]
fn migrate_rename_and_reopen_chat_without_persisting_drafts() {
    let mut panel = Assistant {
        history: serde_json::from_str(r#"[["original","answer"]]"#).unwrap(),
        ..Default::default()
    };
    assert_eq!(panel.history.name(), "original");
    panel.history.title = "renamed".into();
    panel.prompt = "unfinished".into();
    panel.new_chat();
    let stored = serde_json::to_string(&panel.chats).unwrap();
    assert!(!stored.contains("unfinished"));
    let saved: Vec<History> = serde_json::from_str(&stored).unwrap();
    assert_eq!(saved[0].name(), "renamed");
    panel.history.turns.push(("other".into(), "reply".into()));
    panel.open_chat(0);
    assert_eq!(panel.prompt, "unfinished");
    panel.remove_chat(None);
    assert_eq!(panel.history.name(), "other");
    assert!(panel.chats.is_empty());
}

//! Local transcripts only. Never persist provider credentials, tool payloads or pending edits.
use super::{provider, Assistant, History};
use crate::{config, settings::RenderSettings};
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
};

#[derive(Default, serde::Serialize, serde::Deserialize)]
struct Archive {
    project: PathBuf,
    endpoint: String,
    history: History,
    chats: Vec<History>,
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
        data.chats.retain(|chat| !chat.is_empty());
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
                history: self.history.clone(),
                chats: self.chats.clone(),
            };
            serde_json::to_writer(&mut tmp, &data).ok()?;
            tmp.persist(file).ok()?;
            Some(())
        };
        if write().is_none() {
            self.error = Some(config::ui_text().assistant.save_error.clone())
        }
    }
    pub(super) fn branch(&mut self, index: usize) {
        let history = self.history[..index].to_vec();
        let prompt = self.history[index].0.clone();
        self.new_chat();
        self.history = history;
        self.prompt = prompt;
    }
}
#[test]
fn archive_does_not_store_provider_configuration() {
    let archive = Archive {
        history: vec![("prompt".into(), "answer".into())],
        ..Default::default()
    };
    let raw = serde_json::to_value(&archive).unwrap();
    assert!(raw.get("key").is_none());
    let loaded: Archive = serde_json::from_value(raw).unwrap();
    assert_eq!(loaded.history, archive.history);
}

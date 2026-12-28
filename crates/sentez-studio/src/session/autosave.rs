use super::*;
use std::fs;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Default)]
pub(super) struct Autosave {
    pending: Option<(PathBuf, SystemTime)>,
    output: Option<PathBuf>,
    /// The place a recovered copy came from; its backups go beside it until the first save.
    origin: Option<PathBuf>,
    deadline: Option<Instant>,
    written: Option<u64>,
    load_error: Option<String>,
    pub(super) recovered: bool,
}

fn prefix(source: &Path) -> Option<String> {
    let name = source.file_name()?.to_str()?;
    Some(format!(
        "{name}{}",
        config::editor_defaults().autosave_suffix
    ))
}

impl Autosave {
    /// The work is now in `target`, so this session's backup is stale. Files this session did
    /// not write stay.
    pub(super) fn saved(&mut self, target: &Path) {
        if let Some(stale) = self.output.take() {
            if target.canonicalize().map_or(true, |target| target != stale) {
                // A leftover is harmless: it is older than the save, so it is never offered.
                let _ = fs::remove_file(stale);
            }
        }
        *self = Self::default();
    }

    pub(super) fn discover(&mut self, source: &Path) {
        let Ok(source) = source.canonicalize() else {
            return;
        };
        let Some(prefix) = prefix(&source) else {
            return;
        };
        let Ok(saved) = fs::metadata(&source).and_then(|m| m.modified()) else {
            return;
        };
        let Some(dir) = source.parent() else { return };
        let Ok(files) = fs::read_dir(dir) else { return };
        self.pending = files
            .flatten()
            .filter_map(|entry| {
                entry
                    .file_name()
                    .to_str()?
                    .strip_prefix(&prefix)?
                    .parse::<u128>()
                    .ok()?;
                let meta = entry.metadata().ok()?;
                let time = meta.modified().ok()?;
                (meta.is_file() && meta.len() > 0 && time > saved).then(|| (entry.path(), time))
            })
            .max_by_key(|(_, time)| *time);
    }

    fn write(&mut self, source: &Path, dm: &DataModel) -> Result<(), String> {
        let path: &Path = if let Some(path) = &self.output {
            path
        } else {
            let source = source.canonicalize().map_err(|e| e.to_string())?;
            let base = prefix(&source).ok_or_else(|| source.display().to_string())?;
            let stamp = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_err(|e| e.to_string())?;
            let path = source.with_file_name(format!("{base}{}", stamp.as_nanos()));
            fs::File::create_new(&path).map_err(|e| e.to_string())?;
            self.output.insert(path)
        };
        sentez_project::place::save(dm, path).map_err(|e| e.to_string())?;
        self.written = Some(dm.revision());
        Ok(())
    }
}

impl EditorSession {
    /// Schedule a separate recovery file without changing the user's save point.
    pub(crate) fn autosave_due(&mut self, now: Instant) -> Option<Duration> {
        let source = self.path.clone().or_else(|| self.autosave.origin.clone())?;
        if self.is_playing() || self.autosave.pending.is_some() {
            return None;
        }
        if self.gesture.is_some() {
            return None;
        }
        if !self.dirty {
            if self.autosave.output.is_some() {
                self.autosave.saved(&source);
            }
            self.autosave.deadline = None;
            return None;
        }
        let dm = self.dm.borrow();
        if self.autosave.written == Some(dm.revision()) {
            return None;
        }
        let interval = Duration::from_secs(config::editor_defaults().autosave_seconds);
        let deadline = *self.autosave.deadline.get_or_insert(now + interval);
        if now < deadline {
            return Some(deadline - now);
        }
        self.autosave.deadline = Some(now + interval);
        if let Err(error) = self.autosave.write(&source, &dm) {
            self.error(format!("{}: {error}", config::ui_text().autosave.failed));
            return Some(interval);
        }
        None
    }

    fn choose_recovery(&mut self, restore: bool) {
        let Some((path, _)) = self.autosave.pending.as_ref() else {
            return;
        };
        if !restore {
            self.autosave.pending = None;
            self.autosave.load_error = None;
            return;
        }
        let path = path.clone();
        match sentez_project::place::load(sentez_reflection::embedded(), &path) {
            Ok((dm, warnings)) => {
                let mut copy = Self::with_model(dm, None);
                copy.snap = self.snap;
                copy.log = self.log.clone();
                copy.dirty = true;
                copy.report_load(path, warnings);
                copy.autosave.pending = None;
                copy.autosave.recovered = true;
                copy.autosave.origin = self.path.clone();
                *self = copy;
            }
            Err(error) => self.autosave.load_error = Some(error.to_string()),
        }
    }

    pub(crate) fn recovery_prompt(&mut self, ctx: &egui::Context) -> bool {
        let Some((path, modified)) = &self.autosave.pending else {
            return false;
        };
        let labels = &config::ui_text().autosave;
        let mut choice = None;
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(&labels.title);
            ui.label(&labels.hint);
            ui.label(path.display().to_string());
            ui.label(format!(
                "{}: {}",
                labels.age,
                modified.elapsed().unwrap_or_default().as_secs()
            ));
            if let Some(error) = &self.autosave.load_error {
                ui.label(error);
            }
            ui.horizontal(|ui| {
                if ui.button(&labels.restore).clicked() {
                    choice = Some(true);
                }
                if ui.button(&labels.original).clicked() {
                    choice = Some(false);
                }
            });
        });
        if let Some(restore) = choice {
            self.choose_recovery(restore);
            ctx.request_repaint();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovery_is_explicit_and_never_records_play_or_advances_save_history() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("game.snplace");
        let mut s = EditorSession::new();
        s.save_to(source.clone()).unwrap();
        let original = fs::read(&source).unwrap();
        fs::File::options()
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
            .unwrap();
        let now = Instant::now();
        assert!(s.autosave_due(now).is_none());
        s.insert("Part");
        let id = s.primary().unwrap();
        s.rename(id, "RecoveredPart");
        let due = now + s.autosave_due(now).unwrap();
        s.play();
        assert!(s.is_playing());
        assert!(s.autosave_due(due).is_none());
        assert!(s.autosave.output.is_none());
        s.stop();
        assert!(s.autosave_due(due).is_none());
        let backup = s.autosave.output.clone().unwrap();
        assert!(s.dirty && s.history.is_dirty());
        assert_eq!(fs::read(&source).unwrap(), original);
        assert!(fs::read_to_string(&backup)
            .unwrap()
            .contains("RecoveredPart"));

        let mut reopened = EditorSession::new();
        reopened.open(source.clone());
        assert!(reopened.autosave.pending.is_some());
        reopened.choose_recovery(false);
        assert_eq!(reopened.path.as_ref(), Some(&source));
        assert!(!reopened.dirty);
        reopened.open(source.clone());
        reopened.choose_recovery(true);
        assert!(reopened.dirty && reopened.path.is_none());
        assert!(sentez_project::place::to_json(&reopened.dm.borrow())
            .unwrap()
            .contains("RecoveredPart"));
        reopened.insert("Part");
        reopened.undo();
        assert!(reopened.dirty);
        assert!(reopened.save_to(dir.path().to_owned()).is_err());
        assert_eq!(fs::read(&source).unwrap(), original);
        assert!(backup.is_file());
        reopened
            .save_to(dir.path().join("restored.snplace"))
            .unwrap();
        assert!(!reopened.dirty);
    }

    #[test]
    fn invalid_recovery_does_not_replace_the_open_model() {
        let mut s = EditorSession::new();
        let before = s.dm.clone();
        let file = tempfile::NamedTempFile::new().unwrap();
        s.autosave.pending = Some((file.path().to_owned(), SystemTime::now()));
        s.choose_recovery(true);
        assert!(Rc::ptr_eq(&s.dm, &before));
        assert!(s.autosave.load_error.is_some());
        s.choose_recovery(false);
        assert!(s.autosave.pending.is_none());
    }

    /// A saved place with one unsaved edit, autosaved once.
    fn autosaved(source: &Path) -> (EditorSession, PathBuf) {
        let mut s = EditorSession::new();
        s.save_to(source.to_owned()).unwrap();
        fs::File::options()
            .write(true)
            .open(source)
            .unwrap()
            .set_modified(UNIX_EPOCH + Duration::from_secs(1_700_000_000))
            .unwrap();
        s.insert("Part");
        let now = Instant::now();
        let due = now + s.autosave_due(now).unwrap();
        assert!(s.autosave_due(due).is_none());
        let backup = s.autosave.output.clone().unwrap();
        (s, backup)
    }

    #[test]
    fn undo_to_saved_retires_current_backup() {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, backup) = autosaved(&dir.path().join("game.snplace"));
        s.undo();
        s.autosave_due(Instant::now());
        assert!(!backup.exists());
    }

    #[test]
    fn cancel_gesture_keeps_redo_and_skips_autosave() {
        let dir = tempfile::tempdir().unwrap();
        let (mut s, _) = autosaved(&dir.path().join("game.snplace"));
        s.undo();
        assert!(s.history.can_redo());
        s.begin_gesture("drag");
        s.edit("drag", Some("drag".into()), |dm| {
            dm.set_attribute(dm.root(), "drag", Some(sentez_types::Variant::Bool(true)))
        });
        s.cancel_gesture();
        assert!(s.history.can_redo());
        s.redo();
        assert!(s.dirty);
        s.begin_gesture("drag");
        assert!(s.autosave_due(Instant::now()).is_none());
    }

    #[test]
    fn a_successful_save_removes_only_this_sessions_stale_backup() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("game.snplace");
        let (mut s, backup) = autosaved(&source);
        let other = backup.with_file_name(format!(
            "{}1",
            prefix(&source.canonicalize().unwrap()).unwrap()
        ));
        fs::write(&other, "another session").unwrap();
        assert!(s.save_to(dir.path().to_owned()).is_err());
        assert!(backup.is_file(), "a failed save keeps the backup");
        s.save_to(source).unwrap();
        assert!(!backup.exists());
        assert!(other.is_file());
    }

    #[test]
    fn a_recovered_copy_is_autosaved_before_its_first_save() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("game.snplace");
        let (_, restored) = autosaved(&source);
        let original = fs::read(&source).unwrap();
        let content = fs::read(&restored).unwrap();

        let mut s = EditorSession::new();
        s.open(source.clone());
        s.choose_recovery(true);
        assert!(s.path.is_none());
        s.insert("Part");
        let now = Instant::now();
        let due = now + s.autosave_due(now).expect("recovered copy is scheduled");
        assert!(s.autosave_due(due).is_none());
        let backup = s
            .autosave
            .output
            .clone()
            .expect("recovered copy is written");
        assert_ne!(backup, restored);
        assert_eq!(fs::read(&source).unwrap(), original);
        assert_eq!(fs::read(&restored).unwrap(), content);

        s.save_to(dir.path().join("restored.snplace")).unwrap();
        assert!(!backup.exists());
        assert!(restored.is_file(), "an earlier session's file is not ours");
    }
}

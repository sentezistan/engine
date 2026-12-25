use super::*;

impl EditorSession {
    #[cfg(test)]
    pub fn new_place(&mut self, t: &sentez_project::templates::Template) {
        match sentez_project::templates::instantiate(sentez_reflection::embedded(), t) {
            Ok(dm) => {
                self.stop();
                let snap = self.snap;
                *self = Self::with_model(dm, None);
                self.snap = snap
            }
            Err(e) => self.error(e),
        }
    }

    pub fn open(&mut self, path: PathBuf) {
        match sentez_project::place::load(sentez_reflection::embedded(), &path) {
            Ok((dm, warnings)) => {
                self.stop();
                let log = self.log.clone();
                *self = Self::with_model(dm, Some(path.clone()));
                self.log = log;
                self.info(format!("Opened {}", path.display()));
                self.report_load(path, warnings);
            }
            Err(e) => self.error(sentez_types::text::fill(
                "studio_persistence.could_not_open",
                &[&path.display(), &e],
            )),
        }
    }

    pub(crate) fn report_load(&mut self, source: PathBuf, warnings: Vec<String>) {
        if warnings.is_empty() {
            return;
        }
        self.error(config::recovery_labels().hint.as_str());
        for w in &warnings {
            self.log.push(sentez_luau::LogKind::Warning, w, 0.0);
        }
        self.recovery = Some(Recovery {
            canonical: source.canonicalize().unwrap_or_else(|_| source.clone()),
            source,
            report: warnings,
            visible: true,
        });
    }

    pub(crate) fn protects_original(&mut self, path: &std::path::Path) -> bool {
        let Some(recovery) = &mut self.recovery else {
            return false;
        };
        if path == recovery.source
            || path == recovery.canonical
            || path.canonicalize().is_ok_and(|p| p == recovery.canonical)
        {
            recovery.visible = true;
            self.error(config::recovery_labels().hint.as_str());
            return true;
        }
        false
    }

    pub fn save_to(&mut self, path: PathBuf) -> Result<(), SaveError> {
        if self.protects_original(&path) {
            return Err(SaveError::Protected);
        }
        if self.is_playing() {
            self.error(sentez_types::text::get(
                "studio_persistence.stop_play_before_saving",
            ));
            return Err(SaveError::Playing);
        }
        match sentez_project::place::save(&self.dm.borrow(), &path) {
            Ok(()) => {
                self.info(format!("Saved {}", path.display()));
                if let Some(recovery) = &mut self.recovery {
                    recovery.visible = false;
                }
                self.path = Some(path);
                self.history.mark_saved();
                self.last_edit = None;
                self.dirty = false;
                self.documents.baseline.clear();
                Ok(())
            }
            Err(e) => {
                self.error(sentez_types::text::fill(
                    "studio_persistence.save_failed",
                    &[&e],
                ));
                Err(SaveError::Write)
            }
        }
    }
}

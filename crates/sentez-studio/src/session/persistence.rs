use super::*;

impl Recovery {
    fn can_overwrite(&self, dm: &DataModel) -> bool {
        let Some(entries) = &self.preserved else {
            return false;
        };
        let attached = |id| id == dm.root() || dm.is_ancestor_of(dm.root(), id);
        entries.iter().all(|(id, saved)| {
            let Some(inst) = dm.instance(*id) else {
                return false;
            };
            attached(*id)
                && inst.preserved.nodes == saved.nodes
                && inst.preserved.props == saved.props
                && inst.preserved.refs == saved.refs
                && saved.props.values().all(|v| match v {
                    Variant::Ref(Some(target)) => attached(*target),
                    _ => true,
                })
                && saved
                    .refs
                    .keys()
                    .all(|key| matches!(inst.props.get(key), None | Some(Variant::Ref(None))))
        })
    }
}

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
                self.adopt_legacy_starters();
            }
            Err(e) => self.error(sentez_types::text::fill(
                "studio_persistence.could_not_open",
                &[&path.display(), &e],
            )),
        }
    }

    /// A pre-template place gets its default content here, visibly and once, so that Play never
    /// restores what the user later deletes. Nothing reaches the file until it is saved.
    fn adopt_legacy_starters(&mut self) {
        if self.recovery.is_some() {
            return;
        }
        let added = sentez_dom::starters::ensure(&mut self.dm.borrow_mut());
        match added {
            Ok(added) if !added.is_empty() => {
                let names: Vec<&str> = added.iter().map(|a| a.name).collect();
                self.info(sentez_types::text::fill(
                    "studio_persistence.adopted_defaults",
                    &[&names.join(", ")],
                ));
            }
            Ok(_) => {}
            Err(e) => self.error(e),
        }
    }

    /// Replaces `StarterPlayer`'s character model with the editable block rig, as one undo step.
    pub fn use_block_character(&mut self, starter_player: InstanceId) {
        let name = &sentez_dom::character::CONFIG.starter_character;
        let result = self.edit(name, None, |dm| {
            if let Some(old) = dm.find_first_child(starter_player, name, false) {
                dm.destroy(old);
            }
            let model = sentez_dom::block_character::build(dm)?;
            dm.set_parent(model, Some(starter_player))
        });
        if let Err(e) = result {
            self.error(e.to_string());
        }
    }

    pub(crate) fn report_load(&mut self, source: PathBuf, warnings: Vec<String>) {
        self.autosave.discover(&source);
        if warnings.is_empty() {
            return;
        }
        for w in &warnings {
            self.log.push(sentez_luau::LogKind::Warning, w, 0.0);
        }
        let preserved = {
            let dm = self.dm.borrow();
            sentez_project::place::retains_source(&dm, &source).then(|| {
                std::iter::once(dm.root())
                    .chain(dm.descendants(dm.root()))
                    .filter_map(|id| {
                        let p = &dm.instance(id)?.preserved;
                        (!p.nodes.is_empty() || !p.props.is_empty() || !p.refs.is_empty())
                            .then(|| (id, p.clone()))
                    })
                    .collect()
            })
        };
        let visible = preserved.is_none();
        if visible {
            self.error(config::recovery_labels().hint.as_str());
        }
        self.recovery = Some(Recovery {
            preserved,
            canonical: source.canonicalize().unwrap_or_else(|_| source.clone()),
            source,
            report: warnings,
            visible,
        });
    }

    pub(crate) fn protects_original(&mut self, path: &std::path::Path, whole_place: bool) -> bool {
        let Some(recovery) = &mut self.recovery else {
            return false;
        };
        if path == recovery.source
            || path == recovery.canonical
            || path.canonicalize().is_ok_and(|p| p == recovery.canonical)
        {
            if whole_place && recovery.can_overwrite(&self.dm.borrow()) {
                return false;
            }
            recovery.visible = true;
            self.error(config::recovery_labels().hint.as_str());
            return true;
        }
        false
    }

    pub fn save_to(&mut self, path: PathBuf) -> Result<(), SaveError> {
        if self.protects_original(&path, true) {
            return Err(SaveError::Protected);
        }
        if self.is_playing() {
            self.error(sentez_types::text::get(
                "studio_persistence.stop_play_before_saving",
            ));
            return Err(SaveError::Playing);
        }
        self.commit_gui_text();
        match sentez_project::place::save(&self.dm.borrow(), &path) {
            Ok(()) => {
                self.info(sentez_types::text::fill(
                    "studio_persistence.saved",
                    &[&path.display()],
                ));
                self.autosave.saved(&path);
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

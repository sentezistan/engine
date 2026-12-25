use super::*;

impl EditorSession {
    /// Runs `f` as one undoable step. With a `merge_key`, repeated calls within 600 ms
    /// (a drag, typing in a field) collapse into a single undo entry.
    pub fn edit<R>(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        f: impl FnOnce(&mut DataModel) -> R,
    ) -> R {
        self.edit_at(label, merge_key, f, Instant::now())
    }

    pub(super) fn edit_at<R>(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        f: impl FnOnce(&mut DataModel) -> R,
        now: Instant,
    ) -> R {
        if self.play.is_some() {
            return f(&mut self.dm.borrow_mut());
        }
        let (r, ops) = {
            let mut dm = self.dm.borrow_mut();
            dm.begin_recording();
            let r = f(&mut dm);
            (r, dm.end_recording())
        };
        if ops.is_empty() {
            return r;
        }
        self.dirty = true;
        let merge = match (&merge_key, &self.last_edit) {
            (Some(k), Some((lk, t))) => {
                k == lk
                    && now.saturating_duration_since(*t).as_millis()
                        < u128::from(crate::config::editor_defaults().edit_merge_ms)
            }
            _ => false,
        };
        if merge {
            self.history.extend_last(ops);
        } else {
            self.history.commit(label, ops);
        }
        self.last_edit = merge_key.map(|k| (k, now));
        r
    }

    pub fn set_property(&mut self, id: InstanceId, name: &str, value: Variant) {
        let key = format!("{id}.{name}");
        let result = self.edit(
            &sentez_types::text::fill("studio_editing.set", &[&name]),
            Some(key),
            |dm| dm.set_property(id, name, value),
        );
        match result {
            Ok(_) => self.note_ignored_property(id, name),
            Err(e) => self.error(e.to_string()),
        }
    }

    /// Properties the skinned character mesh does not render are accepted but reported once per edit.
    pub(super) fn note_ignored_property(&self, id: InstanceId, name: &str) {
        let cfg = &sentez_dom::character::CONFIG;
        let notice = {
            let dm = self.dm.borrow();
            (cfg.ignored_properties.iter().any(|p| p == name)
                && sentez_dom::character::skinned_mesh(&dm, id))
            .then(|| {
                cfg.ignored_notice
                    .replace("{property}", name)
                    .replace("{name}", dm.name(id))
            })
        };
        if let Some(text) = notice {
            self.log.push(sentez_luau::LogKind::Warning, text, 0.0);
        }
    }

    pub(crate) fn commit_box(&mut self, ids: Vec<InstanceId>) {
        self.last_edit = None;
        self.history.commit_selection(
            &config::explorer().marquee.label,
            std::mem::replace(&mut self.selection, ids.clone()),
            ids,
        );
    }

    pub fn undo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        self.last_edit = None;
        let target = self.history.selection_target(false).map(<[_]>::to_vec);
        let changed = self.history.undo(&mut dm);
        if let Some(ids) = target {
            self.selection = ids;
        } else if changed {
            self.dirty = self.autosave.recovered || self.history.is_dirty();
        }
    }

    pub fn redo(&mut self) {
        let mut dm = self.dm.borrow_mut();
        self.last_edit = None;
        let target = self.history.selection_target(true).map(<[_]>::to_vec);
        let changed = self.history.redo(&mut dm);
        if let Some(ids) = target {
            self.selection = ids;
        } else if changed {
            self.dirty = self.autosave.recovered || self.history.is_dirty();
        }
    }
}

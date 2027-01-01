use super::*;

/// A held pointer editing one value: one undo step, however long it rests.
pub(super) struct Gesture {
    key: String,
    branch: Option<sentez_dom::RedoBranch>,
    dirty: bool,
}

impl EditorSession {
    fn trim_history(&mut self) {
        let defaults = config::editor_defaults();
        self.history.trim(defaults.undo_steps.max(1));
        if self.gesture.is_some() || self.is_playing() {
            return;
        }
        let protected = self
            .selection
            .iter()
            .chain(&self.open_scripts)
            .copied()
            .chain(
                self.clipboard
                    .iter()
                    .flat_map(|&(root, parent)| std::iter::once(root).chain(parent)),
            )
            .chain(self.gui_text.as_ref().map(|g| g.id))
            .chain(self.documents.keyboard);
        if let Ok(mut dm) = self.dm.try_borrow_mut() {
            self.history
                .collect_detached(&mut dm, protected, defaults.retirement_batch);
        }
    }
    /// Until [`Self::end_gesture`], edits merged under `key` form a single undo step.
    pub(crate) fn begin_gesture(&mut self, key: &str) {
        if self.gesture.as_ref().is_none_or(|g| g.key != key) {
            self.last_edit = None;
            self.gesture = Some(Gesture {
                key: key.to_owned(),
                branch: None,
                dirty: self.dirty,
            });
        }
    }

    pub(crate) fn end_gesture(&mut self) {
        if let Some(gesture) = self.gesture.take() {
            if let Some(branch) = gesture.branch {
                self.history.discard_branch(branch);
            }
            self.trim_history();
            self.last_edit = None;
        }
    }

    /// Revert the temporary step and reinstate the previous redo branch.
    pub(crate) fn cancel_gesture(&mut self) {
        let Some(gesture) = self.gesture.take() else {
            return;
        };
        self.last_edit = None;
        let Some(branch) = gesture.branch else { return };
        if self.history.cancel_last(&mut self.dm.borrow_mut()) {
            self.history.restore_redo(branch);
            self.dirty = gesture.dirty;
        }
    }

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

    /// Fallible multi-object edits commit their changes and history together.
    pub(crate) fn try_edit<R, E>(
        &mut self,
        label: &str,
        f: impl FnOnce(&mut DataModel) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut staged = self.dm.borrow().clone();
        staged.begin_recording();
        let result = f(&mut staged)?;
        let ops = staged.end_recording();
        *self.dm.borrow_mut() = staged;
        if !self.is_playing() {
            self.record_edit(label, None, Instant::now(), ops);
        }
        Ok(result)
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
        self.record_edit(label, merge_key, now, ops);
        r
    }

    fn record_edit(
        &mut self,
        label: &str,
        merge_key: Option<String>,
        now: Instant,
        mut ops: Vec<sentez_dom::Op>,
    ) {
        if ops.is_empty() {
            return;
        }
        self.prefab_index.propagate(&mut self.dm.borrow_mut(), &mut ops);
        self.dirty = true;
        let held = self
            .gesture
            .as_mut()
            .filter(|g| merge_key.as_ref() == Some(&g.key));
        let merge = match held {
            Some(gesture) if gesture.branch.is_some() => true,
            Some(gesture) => {
                gesture.branch = Some(self.history.suspend_redo());
                false
            }
            None => {
                if let Some(gesture) = self.gesture.take() {
                    if let Some(branch) = gesture.branch {
                        self.history.discard_branch(branch);
                    }
                }
                match (&merge_key, &self.last_edit) {
                    (Some(k), Some((lk, t))) => {
                        k == lk
                            && now.saturating_duration_since(*t).as_millis()
                                < u128::from(crate::config::editor_defaults().edit_merge_ms)
                    }
                    _ => false,
                }
            }
        };
        if merge {
            self.history.extend_last(ops);
        } else {
            self.history.commit(label, ops);
        }
        if self.gesture.is_none() {
            self.trim_history();
        }
        self.last_edit = merge_key.map(|k| (k, now));
    }

    /// Script commands borrow the model themselves, so no RefMut may span execution.
    pub(crate) fn run_command(&mut self, text: &str) {
        let label = sentez_types::text::get("studio_command_bar.command_bar");
        if let Some(play) = &self.play {
            let _ = play.runtime.run_source(text, label, None);
            return;
        }
        let rt = match LuauRuntime::new(self.dm.clone(), self.log.clone(), RunMode::Edit) {
            Ok(rt) => rt,
            Err(e) => {
                self.error(e.to_string());
                return;
            }
        };
        self.dm.borrow_mut().begin_recording();
        let _ = rt.run_source(text, label, None);
        rt.shutdown();
        let ops = self.dm.borrow_mut().end_recording();
        if !ops.is_empty() {
            self.record_edit(label, None, Instant::now(), ops);
            self.prune();
        }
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
                && sentez_dom::mesh_part::skinned_mesh(&dm, id))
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
        self.trim_history();
    }

    pub fn undo(&mut self) {
        self.prefab_index.invalidate();
        self.gesture = None;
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
        self.prefab_index.invalidate();
        self.gesture = None;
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

#[test]
fn failed_edit_does_not_publish_partial_state() {
    let mut s = EditorSession::new();
    let count = s.dm.borrow().len();
    let result = s.try_edit("abort", |dm| {
        dm.create("Part").unwrap();
        Err::<(), _>(())
    });
    assert!(result.is_err());
    assert_eq!(s.dm.borrow().len(), count);
    assert!(!s.history.can_undo());
}

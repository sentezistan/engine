use super::*;

impl EditorSession {
    pub fn select(&mut self, id: InstanceId, additive: bool) {
        if additive {
            if let Some(pos) = self.selection.iter().position(|s| *s == id) {
                self.selection.remove(pos);
            } else {
                self.selection.push(id);
            }
        } else {
            self.selection = vec![id];
        }
    }

    pub fn clear_selection(&mut self) {
        self.selection.clear();
    }

    pub fn primary(&self) -> Option<InstanceId> {
        self.selection.last().copied()
    }

    /// Drops selected / open-script ids whose instances were deleted.
    pub fn prune(&mut self) {
        let dm = self.dm.borrow();
        self.selection
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        self.open_scripts
            .retain(|i| dm.exists(*i) && dm.is_in_game(*i));
        if let Tab::Script(s) = self.tab {
            if !self.open_scripts.contains(&s) {
                self.tab = Tab::Viewport;
            }
        }
    }

    pub fn delete_selection(&mut self) {
        let ids = self.movable_selection();
        if ids.is_empty() {
            return;
        }
        self.selection.clear();
        self.edit("Delete", None, |dm| {
            for id in ids {
                let _ = dm.set_parent(id, None);
            }
        });
    }

    pub fn duplicate_selection(&mut self) {
        let mut ids = self.movable_selection();
        let created = self.edit(
            sentez_types::text::get("studio_selection.duplicate"),
            None,
            |dm| {
                ids.retain(|&id| dm.is_archivable(id));
                let Ok(out) = dm.clone_forest(&ids) else {
                    return Vec::new();
                };
                for (&copy, id) in out.iter().zip(ids) {
                    if dm.set_parent(copy, dm.parent(id)).is_err() {
                        for id in out {
                            dm.destroy(id);
                        }
                        return Vec::new();
                    }
                }
                out
            },
        );
        if !created.is_empty() {
            self.selection = created;
        }
    }

    pub fn open_script(&mut self, id: InstanceId) {
        if !self
            .dm
            .borrow()
            .is_a(id, &config::theme().metrics.document_class)
        {
            return;
        }
        if !self.open_scripts.contains(&id) {
            self.open_scripts.push(id);
        }
        self.documents.focus = Some(Tab::Script(id));
        self.tab = Tab::Script(id);
    }
}

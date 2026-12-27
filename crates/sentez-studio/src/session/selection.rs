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

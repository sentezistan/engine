use super::*;

impl EditorSession {
    /// Default starter scripts the place lacks (older places saved before they were templated).
    pub fn missing_defaults(&self) -> Vec<&'static str> {
        let dm = self.dm.borrow();
        [false, true]
            .into_iter()
            .filter_map(|c| sentez_dom::starters::container(&dm, c))
            .flat_map(|p| sentez_dom::starters::missing(&dm, p))
            .collect()
    }

    /// A pre-template place gets its default content here, visibly and once, so that Play never
    /// restores what the user later deletes. Nothing reaches the file until it is saved.
    pub(super) fn adopt_legacy_starters(&mut self) {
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
        let replacement = {
            let mut dm = self.dm.borrow_mut();
            if dm.class(starter_player) != Some(sentez_dom::starters::CONFIG.service.as_str()) {
                return;
            }
            sentez_dom::block_character::build(&mut dm)
        };
        let model = match replacement {
            Ok(model) => model,
            Err(error) => {
                self.error(error.to_string());
                return;
            }
        };
        let result = self.edit(name, None, |dm| {
            let old = dm.find_first_child(starter_player, name, false);
            dm.set_parent(model, Some(starter_player))?;
            // Keep the original subtree alive so undo restores its IDs and references.
            if let Some(old) = old {
                dm.set_parent(old, None)?;
            }
            Ok::<_, sentez_dom::DomError>(())
        });
        if let Err(error) = result {
            self.error(error.to_string());
        }
        self.prune();
    }
}

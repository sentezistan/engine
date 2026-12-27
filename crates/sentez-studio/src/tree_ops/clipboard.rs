use super::*;

impl EditorSession {
    pub(super) fn prepare_clipboard(&mut self, ids: &[InstanceId]) -> Result<(), String> {
        let mut dm = self.dm.borrow_mut();
        let copies = clone_selection(&mut dm, ids)?;
        let ready = copies
            .into_iter()
            .zip(ids.iter().map(|&id| dm.parent(id)))
            .collect();
        for (old, _) in std::mem::replace(&mut self.clipboard, ready) {
            if dm.exists(old) {
                dm.destroy(old);
            }
        }
        Ok(())
    }

    pub(super) fn transfer_selection(&mut self, cut: bool) {
        let ids = self.movable_selection();
        if ids.is_empty() {
            return;
        }
        if let Err(e) = self.prepare_clipboard(&ids) {
            self.error(e);
        } else if cut {
            self.selection = ids;
            self.delete_selection();
        }
    }

    pub fn duplicate_selection(&mut self) {
        let ids = self.movable_selection();
        if ids.is_empty() {
            return;
        }
        let label = sentez_types::text::get("studio_selection.duplicate");
        let result = self.edit(label, None, |dm| {
            let copies = clone_selection(dm, &ids)?;
            for (&copy, id) in copies.iter().zip(ids) {
                if let Err(error) = dm.set_parent(copy, dm.parent(id)) {
                    for &id in &copies {
                        dm.destroy(id);
                    }
                    return Err(error.to_string());
                }
            }
            Ok(copies)
        });
        match result {
            Ok(copies) => self.selection = copies,
            Err(error) => self.error(error),
        }
    }

    pub fn copy_selection(&mut self) {
        self.transfer_selection(false);
    }

    pub fn cut_selection(&mut self) {
        self.transfer_selection(true);
    }

    /// `into_selection` is Paste Into; otherwise each item returns to its original parent (Workspace if gone).
    pub fn paste(&mut self, into_selection: bool) {
        let items = self.clipboard.clone();
        let target = self.primary();
        let report = self.edit(
            sentez_types::text::get("studio_clipboard.paste"),
            None,
            |dm| {
                let mut report = Vec::new();
                let mut roots = Vec::new();
                let mut parents = Vec::new();
                for (clip, origin) in items {
                    let parent = if into_selection {
                        target
                    } else {
                        origin
                            .filter(|o| dm.is_in_game(*o))
                            .or_else(|| dm.find_service(sentez_types::names::Workspace))
                    };
                    let valid = parent
                        .ok_or_else(|| config::insert_rules().no_target.clone())
                        .and_then(|p| {
                            check_drop(dm, clip, p)?;
                            if !dm.is_archivable(clip) {
                                return Err(config::explorer().copy_blocked.clone());
                            }
                            Ok(p)
                        });
                    match valid {
                        Ok(parent) => {
                            roots.push(clip);
                            parents.push(parent);
                        }
                        Err(e) => report.push((clip, Err(e))),
                    }
                }
                match dm.clone_forest(&roots) {
                    Ok(copies) => {
                        for ((id, copy), parent) in roots.into_iter().zip(copies).zip(parents) {
                            let result = attach(dm, copy, parent);
                            if result.is_err() {
                                dm.destroy(copy);
                            }
                            report.push((id, result));
                        }
                    }
                    Err(bad) => {
                        for id in roots {
                            report.push((
                                id,
                                Err(format!("{}: {bad}", config::explorer().copy_blocked)),
                            ));
                        }
                    }
                }
                report
            },
        );
        let created = self.report_tree(report);
        if !created.is_empty() {
            self.selection = created;
        }
    }

    pub(super) fn report_tree(&self, report: TreeReport) -> Vec<InstanceId> {
        let mut applied = Vec::new();
        for (id, result) in report {
            let name = self.dm.borrow().name(id).to_owned();
            match result {
                Ok(out) => {
                    self.info(format!(
                        "{}: {name} ({id}): {out}",
                        config::insert_rules().accepted
                    ));
                    applied.push(out);
                }
                Err(e) => self.error(format!("{name} ({id}): {e}")),
            }
        }
        applied
    }
}

fn clone_selection(dm: &mut DataModel, ids: &[InstanceId]) -> Result<Vec<InstanceId>, String> {
    let reason = |dm: &DataModel, id| {
        format!(
            "{}: {} ({id})",
            config::explorer().copy_blocked,
            dm.full_name(id)
        )
    };
    for &root in ids {
        if let Some(id) = std::iter::once(root)
            .chain(dm.descendants(root))
            .find(|&id| !dm.is_archivable(id))
        {
            return Err(reason(dm, id));
        }
    }
    dm.clone_forest(ids).map_err(|id| reason(dm, id))
}

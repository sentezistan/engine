use super::*;

impl EditorSession {
    pub fn group_selection(&mut self, class: &str) {
        let ids = self.dm.borrow().selection_roots(&self.selection);
        let Some(&first) = ids.first() else {
            return;
        };
        let (group, report) = self.edit(
            &sentez_types::text::fill("studio_structure.group_as", &[&class]),
            None,
            |dm| {
                let mut report = Vec::new();
                let mut allowed = Vec::new();
                for id in ids {
                    match check_class(dm, id, class) {
                        Ok(()) => allowed.push(id),
                        Err(e) => report.push((id, Err(e))),
                    }
                }
                if allowed.is_empty() {
                    return (None, report);
                }
                let mut staged = dm.clone();
                let result = (|| {
                    let parent = staged
                        .parent(first)
                        .ok_or_else(|| config::insert_rules().no_target.clone())?;
                    let group = staged.create(class).map_err(|e| e.to_string())?;
                    check_drop(&staged, group, parent)?;
                    attach(&mut staged, group, parent)
                })();
                let group = match result {
                    Ok(group) => {
                        for id in allowed {
                            report.push((id, attach(&mut staged, id, group)));
                        }
                        if report.iter().any(|(_, r)| r.is_ok()) {
                            *dm = staged;
                            Some(group)
                        } else {
                            None
                        }
                    }
                    Err(e) => {
                        for id in allowed {
                            report.push((id, Err(e.clone())));
                        }
                        None
                    }
                };
                (group, report)
            },
        );
        self.report_tree(report);
        if let Some(g) = group {
            self.selection = vec![g];
        }
    }

    pub fn ungroup_selection(&mut self) {
        let groups: Vec<InstanceId> = {
            let dm = self.dm.borrow();
            self.movable_selection()
                .into_iter()
                .filter(|i| {
                    dm.is_a(*i, sentez_types::names::Model)
                        || dm.is_a(*i, sentez_types::names::Folder)
                })
                .collect()
        };
        if groups.is_empty() {
            return;
        }
        let freed = self.edit("Ungroup", None, |dm| {
            let mut out = Vec::new();
            for g in groups {
                let Some(parent) = dm.parent(g) else { continue };
                for child in dm.children(g).to_vec() {
                    if dm.set_parent(child, Some(parent)).is_ok() {
                        out.push(child);
                    }
                }
                let _ = dm.set_parent(g, None);
            }
            out
        });
        if !freed.is_empty() {
            self.selection = freed;
        }
    }

    pub fn can_drop(&self, ids: &[InstanceId], parent: InstanceId) -> bool {
        can_drop(&self.dm.borrow(), ids, parent)
    }

    pub fn reparent(&mut self, ids: &[InstanceId], parent: InstanceId) {
        let report = self.edit(
            sentez_types::text::get("studio_structure.reparent"),
            None,
            |dm| {
                ids.iter()
                    .map(|&id| {
                        (
                            id,
                            check_drop(dm, id, parent).and_then(|_| attach(dm, id, parent)),
                        )
                    })
                    .collect()
            },
        );
        self.report_tree(report);
    }

    pub fn rename(&mut self, id: InstanceId, name: &str) {
        if self.dm.borrow().name(id) != name {
            self.set_property(
                id,
                sentez_types::names::Name,
                Variant::String(name.to_owned()),
            );
        }
    }

    pub fn save_selection_to(&mut self, path: std::path::PathBuf) {
        if self.protects_original(&path, false) {
            return;
        }
        let ids = self.movable_selection();
        match sentez_project::place::save_selection(&self.dm.borrow(), &ids, &path) {
            Ok(()) => self.info(format!("Saved {}", path.display())),
            Err(e) => self.error(sentez_types::text::fill(
                "studio_structure.could_not_save",
                &[&path.display(), &e],
            )),
        }
    }
}

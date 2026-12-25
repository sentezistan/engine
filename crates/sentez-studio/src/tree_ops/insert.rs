use super::*;

impl EditorSession {
    pub fn insert(&mut self, class: &str) {
        self.insert_at(class, None);
    }

    pub fn insert_into(&mut self, class: &str, parent: InstanceId) -> Option<InstanceId> {
        self.insert_at(class, Some(parent))
    }

    pub(super) fn insert_at(
        &mut self,
        class: &str,
        explicit: Option<InstanceId>,
    ) -> Option<InstanceId> {
        let entry = config::insertables()
            .iter()
            .find(|i| i.class == class)
            .cloned();
        if entry.is_none() && explicit.is_none() {
            self.error(format!("{class} is not in the insert list"));
            return None;
        }
        let point: Vec3 = self.insert_point;
        let snap = self.snap;
        let selected = self.primary();
        let result = self.edit(
            &sentez_types::text::fill("studio_insert.insert", &[&class]),
            None,
            |dm| -> Result<InstanceId, String> {
                let db = dm.db().clone();
                let parent = match explicit {
                    Some(p) => p,
                    None => {
                        let default = entry.as_ref().map(|e| e.parent.as_str()).unwrap_or("");
                        let container = selected.filter(|s| {
                            matches!(
                                dm.class(*s),
                                Some(sentez_types::names::Model | sentez_types::names::Folder)
                            )
                        });
                        match container {
                            Some(c) => c,
                            None => find_container(dm, default)
                                .ok_or_else(|| format!("no {default} in this place"))?,
                        }
                    }
                };
                let parent_class = dm.class(parent).unwrap_or("").to_owned();
                if !parenting::allowed(&db, class, &parent_class) {
                    return Err(sentez_types::text::fill(
                        "studio_insert.unable_to_insert_into",
                        &[&class, &parent_class],
                    ));
                }
                let id = dm.create(class).map_err(|e| e.to_string())?;
                if let Some(entry) = &entry {
                    for (k, raw) in &entry.props {
                        let v = sentez_project::textprops::parse(&db, class, k, raw)?;
                        dm.set_property(id, k, v).map_err(|e| e.to_string())?;
                    }
                }
                if dm.is_a(id, sentez_types::names::BasePart) {
                    let p = Vector3::new(
                        snap.translation(point.x),
                        snap.translation(point.y),
                        snap.translation(point.z),
                    );
                    dm.set_property(id, sentez_types::names::Position, Variant::Vector3(p))
                        .map_err(|e| e.to_string())?;
                }
                dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
                Ok(id)
            },
        );
        match result {
            Ok(id) => {
                self.selection = vec![id];
                Some(id)
            }
            Err(e) => {
                self.error(e);
                None
            }
        }
    }

    pub(crate) fn movable_selection(&self) -> Vec<InstanceId> {
        let dm = self.dm.borrow();
        let movable: Vec<_> = self
            .selection
            .iter()
            .copied()
            .filter(|i| dm.class(*i).is_some_and(|c| !dm.db().is_service(c)))
            .collect();
        dm.selection_roots(&movable)
    }
}

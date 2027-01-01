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
        let entry = config::insertables().iter().find(|i| i.class == class);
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
                let parent = match explicit {
                    Some(p) => p,
                    None => {
                        let default = entry.map(|e| e.parent.as_str()).unwrap_or("");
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
                let id = create_default(dm, class, parent)?;
                if dm.is_a(id, sentez_types::names::BasePart) {
                    let p = Vector3::new(
                        snap.translation(point.x),
                        snap.translation(point.y),
                        snap.translation(point.z),
                    );
                    dm.set_property(id, sentez_types::names::Position, Variant::Vector3(p))
                        .map_err(|e| e.to_string())?;
                }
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

/// Apply the same insertion rules and class defaults to manual and proposed edits.
pub(crate) fn create_default(
    dm: &mut DataModel,
    class: &str,
    parent: InstanceId,
) -> Result<InstanceId, String> {
    let db = dm.db().clone();
    let entry = config::insertables().iter().find(|i| i.class == class);
    let parent_class = dm.class(parent).unwrap_or("").to_owned();
    if parent == dm.root() || !parenting::allowed(&db, class, &parent_class) {
        return Err(sentez_types::text::fill(
            "studio_insert.unable_to_insert_into",
            &[&class, &parent_class],
        ));
    }
    let id = dm.create(class).map_err(|e| e.to_string())?;
    let defaults = config::insert_rules()
        .defaults
        .iter()
        .filter(|rule| rule.classes.iter().any(|base| db.is_a(class, base)))
        .map(|rule| &rule.props);
    for props in defaults.chain(entry.iter().map(|item| &item.props)) {
        for (k, raw) in props {
            let v = sentez_project::textprops::parse(&db, class, k, raw)?;
            dm.set_property(id, k, v).map_err(|e| e.to_string())?;
        }
    }

    dm.set_parent(id, Some(parent)).map_err(|e| e.to_string())?;
    Ok(id)
}

#[test]
fn inserted_links_are_visible() {
    use sentez_types::names as n;
    let mut session = EditorSession::new();
    let ws = session.dm.borrow().find_service(n::Workspace).unwrap();
    let part = session.insert_into(n::Part, ws).unwrap();
    for class in [n::RopeConstraint, n::RodConstraint, n::SpringConstraint] {
        let id = session.insert_into(class, part).unwrap();
        let dm = session.dm.borrow();
        assert_eq!(dm.property(id, n::Visible).unwrap().as_bool(), Some(true));
    }
}

#[test]
fn inserted_gui_has_visible_bounds() {
    use sentez_dom::gui;
    use sentez_types::{names, Vector2};
    let mut session = EditorSession::new();
    let starter = session
        .dm
        .borrow_mut()
        .get_service(names::StarterGui)
        .unwrap();
    let screen = session.insert_into(names::ScreenGui, starter).unwrap();
    for class in [
        names::Frame,
        names::TextButton,
        names::TextLabel,
        names::ImageLabel,
    ] {
        let id = session.insert_into(class, screen).unwrap();
        let dm = session.dm.borrow();
        let elements = gui::layout(&dm, &gui::screens(&dm, false), Vector2::new(800., 600.));
        let rect = elements.iter().find(|e| e.id == id).unwrap().rect;
        assert_eq!(rect.min.y, 58.);
        assert!(
            rect.max.x > rect.min.x && rect.max.y > rect.min.y,
            "{class}: {rect:?}"
        );
    }
}

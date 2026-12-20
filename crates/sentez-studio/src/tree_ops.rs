//! Explorer-level edits on the session: insert, clipboard, group, reparent, rename, save selection.
//! Every operation is one undo step.

use crate::config;
use crate::parenting;
use crate::session::{find_container, EditorSession};
use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{InstanceId, Variant, Vector3};

impl EditorSession {
    pub fn insert(&mut self, class: &str) {
        self.insert_at(class, None);
    }

    pub fn insert_into(&mut self, class: &str, parent: InstanceId) -> Option<InstanceId> {
        self.insert_at(class, Some(parent))
    }

    fn insert_at(&mut self, class: &str, explicit: Option<InstanceId>) -> Option<InstanceId> {
        let entry = config::insertables()
            .iter()
            .find(|i| i.class == class)
            .cloned();
        if entry.is_none() && explicit.is_none() {
            self.error(format!("{class} is not in the insert list"));
            return None;
        }
        let point: Vec3 = self.insert_point;
        let snap = self.snap.move_step;
        let selected = self.primary();
        let result = self.edit(
            &format!("Insert {class}"),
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
                    return Err(format!("Unable to insert {class} into {parent_class}"));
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
                        (point.x / snap).round() * snap,
                        (point.y / snap).round() * snap,
                        (point.z / snap).round() * snap,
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

    fn prepare_clipboard(&mut self, ids: &[InstanceId]) -> Result<(), String> {
        let mut dm = self.dm.borrow_mut();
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
                return Err(reason(&dm, id));
            }
        }
        let copies = dm.clone_forest(ids).map_err(|id| reason(&dm, id))?;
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

    fn transfer_selection(&mut self, cut: bool) {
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

    pub fn copy_selection(&mut self) {
        self.transfer_selection(false);
    }
    pub fn cut_selection(&mut self) {
        self.transfer_selection(true);
    }

    /// `into_selection` is Paste Into; otherwise each item returns to its original parent (Workspace if gone).
    pub fn paste(&mut self, into_selection: bool) {
        let items: Vec<(InstanceId, Option<InstanceId>)> = {
            let dm = self.dm.borrow();
            self.clipboard
                .iter()
                .copied()
                .filter(|(c, _)| dm.exists(*c))
                .collect()
        };
        if items.is_empty() {
            return;
        }
        let target = self.primary();
        let created = self.edit("Paste", None, |dm| {
            let mut roots = Vec::new();
            let mut parents = Vec::new();
            for (clip, origin) in items {
                let parent = if into_selection {
                    target
                } else {
                    origin
                        .filter(|o| dm.exists(*o) && dm.is_in_game(*o))
                        .or_else(|| dm.get_service(sentez_types::names::Workspace).ok())
                };
                let Some(parent) = parent else {
                    return Vec::new();
                };
                let (Some(class), Some(parent_class)) = (dm.class(clip), dm.class(parent)) else {
                    return Vec::new();
                };
                if !parenting::allowed(dm.db(), class, parent_class) {
                    return Vec::new();
                }
                roots.push(clip);
                parents.push(parent);
            }
            let Ok(out) = dm.clone_forest(&roots) else {
                return Vec::new();
            };
            for (&copy, parent) in out.iter().zip(parents) {
                if dm.set_parent(copy, Some(parent)).is_err() {
                    for id in out {
                        dm.destroy(id);
                    }
                    return Vec::new();
                }
            }
            out
        });
        if created.is_empty() {
            self.error("Unable to paste into the selected object");
        } else {
            self.selection = created;
        }
    }

    /// Groups the selection under a new `class` (Model or Folder) next to the first selected item.
    pub fn group_selection(&mut self, class: &str) {
        let ids = self.movable_selection();
        let Some(first) = ids.first().copied() else {
            return;
        };
        let created = self.edit(&format!("Group as {class}"), None, |dm| {
            let parent = dm.parent(first)?;
            let group = dm.create(class).ok()?;
            dm.set_parent(group, Some(parent)).ok()?;
            for id in ids {
                let _ = dm.set_parent(id, Some(group));
            }
            Some(group)
        });
        if let Some(g) = created {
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
        if !self.can_drop(ids, parent) {
            return;
        }
        let ids = ids.to_vec();
        self.edit("Reparent", None, |dm| {
            for id in &ids {
                let _ = dm.set_parent(*id, Some(parent));
            }
        });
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
        if self.protects_original(&path) {
            return;
        }
        let ids = self.movable_selection();
        match sentez_project::place::save_selection(&self.dm.borrow(), &ids, &path) {
            Ok(()) => self.info(format!("Saved {}", path.display())),
            Err(e) => self.error(format!("Could not save {}: {e}", path.display())),
        }
    }
}

/// A drop is valid when nothing is a service, nothing moves into itself or its own subtree,
/// and the class rules accept every item under the new parent.
pub fn can_drop(dm: &DataModel, ids: &[InstanceId], parent: InstanceId) -> bool {
    if ids.is_empty() || parent == dm.root() || !dm.exists(parent) {
        return false;
    }
    let db = dm.db();
    let parent_class = dm.class(parent).unwrap_or("");
    ids.iter().all(|id| {
        *id != parent
            && !dm.is_descendant_of(parent, *id)
            && dm
                .class(*id)
                .is_some_and(|c| parenting::allowed(db, c, parent_class))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audit_model_selection() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let root = s.insert_into("Model", ws).unwrap();
        let child = s.insert_into("Folder", root).unwrap();
        let part = s.insert_into("Part", child).unwrap();
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("selection.snmodel");
        for ids in [vec![root, part], vec![part, root]] {
            s.selection = ids;
            assert_eq!(s.movable_selection(), [root]);
            s.save_selection_to(path.clone());
            let json = std::fs::read_to_string(&path).unwrap();
            let mut dm = s.dm.borrow_mut();
            let (created, warnings) =
                sentez_project::place::import_model(&mut dm, &json, ws).unwrap();
            assert!(warnings.is_empty());
            assert_eq!(created.len(), 1);
            assert_eq!(dm.children(created[0]).len(), 1);
            assert_eq!(dm.descendants(created[0]).len(), 2);
        }
    }

    fn linked_forest(paste: bool) {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let a = s.insert_into("ObjectValue", ws).unwrap();
        let b = s.insert_into("ObjectValue", ws).unwrap();
        let c = s.insert_into("Part", ws).unwrap();
        let external = s.insert_into("ObjectValue", a).unwrap();
        for (owner, target) in [(a, b), (b, a), (external, c)] {
            s.dm.borrow_mut()
                .set_property(owner, "Value", Variant::Ref(Some(target)))
                .unwrap();
        }
        s.selection = vec![a, b];
        if paste {
            s.copy_selection();
            s.paste(false);
        } else {
            s.duplicate_selection();
        }
        let [x, y] = s.selection[..] else { panic!() };
        assert_ne!(a, x);
        assert_ne!(b, y);
        let dm = s.dm.borrow();
        for (owner, target) in [
            (x, y),
            (y, x),
            (dm.children(x)[0], c),
            (a, b),
            (b, a),
            (external, c),
        ] {
            assert_eq!(
                dm.property(owner, "Value"),
                Some(Variant::Ref(Some(target)))
            );
        }
    }

    #[test]
    fn audit_forest_duplicate() {
        linked_forest(false);
    }

    #[test]
    fn audit_forest_paste() {
        linked_forest(true);
    }

    #[test]
    fn audit_tagged_lifecycle() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let model = s.insert_into("Model", ws).unwrap();
        let child = s.insert_into("Part", model).unwrap();
        s.dm.borrow_mut().add_tag(model, "tracked");
        s.dm.borrow_mut().add_tag(child, "nested");
        s.selection = vec![model];
        s.copy_selection();
        let check = |s: &EditorSession, live: bool| {
            let dm = s.dm.borrow();
            for (tag, id) in [("tracked", model), ("nested", child)] {
                assert_eq!(
                    dm.tagged(tag),
                    live.then_some(id).into_iter().collect::<Vec<_>>()
                );
            }
        };
        check(&s, true);
        s.delete_selection();
        check(&s, false);
        s.play();
        check(&s, false);
        s.play.as_ref().unwrap().runtime.run_source(
            "local cs = game:GetService('CollectionService'); if #cs:GetTagged('tracked') == 0 and #cs:GetTagged('nested') == 0 then print('no detached tags') end",
            "tags",None).unwrap();
        assert!(s
            .log
            .lines()
            .iter()
            .any(|line| line.text == "no detached tags"));
        s.stop();
        check(&s, false);
        s.undo();
        check(&s, true);
    }

    fn workspace(s: &EditorSession) -> InstanceId {
        s.dm.borrow().find_service("Workspace").unwrap()
    }

    fn count(s: &EditorSession) -> usize {
        s.dm.borrow().children(workspace(s)).len()
    }

    fn rejected_cut(mixed: bool, nested: bool, populated: bool) {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let good = s.insert_into("Part", ws).unwrap();
        if populated {
            s.copy_selection();
        }
        let root = s.insert_into("Model", ws).unwrap();
        let blocked = if nested {
            s.insert_into("Part", root).unwrap()
        } else {
            root
        };
        s.dm.borrow_mut()
            .set_property(blocked, "Archivable", Variant::Bool(false))
            .unwrap();
        let name = s.dm.borrow().full_name(blocked);
        let clipboard = s.clipboard.clone();
        let selection = if mixed { vec![good, root] } else { vec![root] };
        s.selection = selection.clone();
        s.history.clear();
        s.dirty = false;
        let before = sentez_project::place::to_json(&s.dm.borrow()).unwrap();
        s.cut_selection();
        assert_eq!(s.selection, selection);
        assert_eq!(s.clipboard, clipboard);
        assert!(clipboard.iter().all(|(id, _)| s.dm.borrow().exists(*id)));
        assert!(!s.dirty && !s.history.can_undo());
        assert_eq!(
            sentez_project::place::to_json(&s.dm.borrow()).unwrap(),
            before
        );
        assert!(s
            .log
            .lines()
            .iter()
            .any(|l| l.text.contains(&name) && l.text.contains("Archivable")));
    }

    #[test]
    fn safe_cut_root() {
        rejected_cut(false, false, false);
    }
    #[test]
    fn safe_cut_mixed() {
        rejected_cut(true, false, false);
    }
    #[test]
    fn safe_cut_descendant() {
        rejected_cut(false, true, false);
    }
    #[test]
    fn safe_cut_clipboard() {
        rejected_cut(true, true, true);
    }
    #[test]
    fn safe_cut_single_undo() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let a = s.insert_into("Part", ws).unwrap();
        let b = s.insert_into("Part", ws).unwrap();
        s.selection = vec![a, b];
        s.history.clear();
        s.cut_selection();
        assert_eq!(s.clipboard.len(), 2);
        assert!([a, b].iter().all(|id| s.dm.borrow().parent(*id).is_none()));
        s.undo();
        assert!([a, b]
            .iter()
            .all(|id| s.dm.borrow().parent(*id) == Some(ws)));
        assert!(!s.history.can_undo());
    }

    #[test]
    fn insert_into_obeys_parenting_rules_and_undoes() {
        let mut s = EditorSession::new();
        let lighting = s.dm.borrow_mut().get_service("Lighting").unwrap();
        assert!(s.insert_into("Part", lighting).is_none());
        let ws = workspace(&s);
        let before = count(&s);
        let part = s.insert_into("Part", ws).unwrap();
        assert_eq!(s.primary(), Some(part));
        assert_eq!(count(&s), before + 1);
        s.undo();
        assert_eq!(count(&s), before);
    }

    #[test]
    fn copy_paste_cut_and_paste_into() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let part = s.insert_into("Part", ws).unwrap();
        let before = count(&s);
        s.selection = vec![part];
        s.copy_selection();
        s.paste(false);
        assert_eq!(count(&s), before + 1);
        s.paste(false);
        assert_eq!(count(&s), before + 2);
        let model = s.insert_into("Model", ws).unwrap();
        s.selection = vec![model];
        s.paste(true);
        assert_eq!(s.dm.borrow().children(model).len(), 1);
        s.selection = vec![part];
        s.cut_selection();
        assert!(!s.dm.borrow().children(ws).contains(&part));
        s.paste(false);
        assert!(s.dm.borrow().children(ws).len() >= before + 2);
    }

    #[test]
    fn group_and_ungroup_round_trip_with_undo() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let a = s.insert_into("Part", ws).unwrap();
        let b = s.insert_into("Part", ws).unwrap();
        s.selection = vec![a, b];
        s.group_selection("Model");
        let group = s.primary().unwrap();
        assert_eq!(s.dm.borrow().class(group), Some("Model"));
        assert_eq!(s.dm.borrow().children(group).len(), 2);
        s.ungroup_selection();
        assert_eq!(s.dm.borrow().parent(a), Some(ws));
        assert!(!s.dm.borrow().children(ws).contains(&group));
        s.undo();
        assert_eq!(s.dm.borrow().parent(a), Some(group));
    }

    #[test]
    fn reparent_rejects_cycles_services_and_bad_parents() {
        let mut s = EditorSession::new();
        let ws = workspace(&s);
        let outer = s.insert_into("Model", ws).unwrap();
        let inner = s.insert_into("Model", outer).unwrap();
        assert!(!s.can_drop(&[outer], inner));
        assert!(!s.can_drop(&[outer], outer));
        assert!(!s.can_drop(&[ws], outer));
        let root = s.dm.borrow().root();
        assert!(!s.can_drop(&[outer], root));
        assert!(s.can_drop(&[inner], ws));
        s.reparent(&[inner], ws);
        assert_eq!(s.dm.borrow().parent(inner), Some(ws));
        s.undo();
        assert_eq!(s.dm.borrow().parent(inner), Some(outer));
    }

    #[test]
    fn rename_is_undoable() {
        let mut s = EditorSession::new();
        let part = s.insert_into("Part", workspace(&s)).unwrap();
        s.rename(part, "Floor");
        assert_eq!(s.dm.borrow().name(part), "Floor");
        s.undo();
        assert_eq!(s.dm.borrow().name(part), "Part");
    }
}

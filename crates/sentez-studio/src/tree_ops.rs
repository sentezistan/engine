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
        let snap = self.snap;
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
        let items = self.clipboard.clone();
        let target = self.primary();
        let report = self.edit("Paste", None, |dm| {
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
        });
        let created = self.report_tree(report);
        if !created.is_empty() {
            self.selection = created;
        }
    }

    fn report_tree(&self, report: TreeReport) -> Vec<InstanceId> {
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

    pub fn group_selection(&mut self, class: &str) {
        let ids = self.dm.borrow().selection_roots(&self.selection);
        let Some(&first) = ids.first() else {
            return;
        };
        let (group, report) = self.edit(&format!("Group as {class}"), None, |dm| {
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
        });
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
        let report = self.edit("Reparent", None, |dm| {
            ids.iter()
                .map(|&id| {
                    (
                        id,
                        check_drop(dm, id, parent).and_then(|_| attach(dm, id, parent)),
                    )
                })
                .collect()
        });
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

type TreeReport = Vec<(InstanceId, Result<InstanceId, String>)>;
fn attach(dm: &mut DataModel, id: InstanceId, parent: InstanceId) -> Result<InstanceId, String> {
    dm.set_parent(id, Some(parent))
        .map(|_| id)
        .map_err(|e| e.to_string())
}
fn check_class(dm: &DataModel, id: InstanceId, parent: &str) -> Result<(), String> {
    let class = dm
        .class(id)
        .ok_or_else(|| sentez_dom::DomError::Missing(id).to_string())?;
    if !parenting::allowed(dm.db(), class, parent) {
        return Err(format!(
            "{}: {class}: {parent}",
            config::insert_rules().blocked
        ));
    }
    Ok(())
}
fn check_drop(dm: &DataModel, id: InstanceId, parent: InstanceId) -> Result<(), String> {
    if id == parent || dm.is_descendant_of(parent, id) {
        return Err(sentez_dom::DomError::Cycle(id).to_string());
    }
    if parent == dm.root() {
        return Err(config::insert_rules().no_target.clone());
    }
    check_class(
        dm,
        id,
        dm.class(parent)
            .ok_or_else(|| sentez_dom::DomError::Missing(parent).to_string())?,
    )
}
pub fn can_drop(dm: &DataModel, ids: &[InstanceId], parent: InstanceId) -> bool {
    ids.iter().any(|&id| check_drop(dm, id, parent).is_ok())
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
#[cfg(test)]
mod batch_tree {
    use super::*;
    fn setup() -> (EditorSession, InstanceId, InstanceId, InstanceId) {
        let mut s = EditorSession::new();
        let ws = s.dm.borrow().find_service("Workspace").unwrap();
        let a = s.insert_into("Part", ws).unwrap();
        let target = s.insert_into("Model", ws).unwrap();
        let b = {
            let mut dm = s.dm.borrow_mut();
            let gui = dm.get_service("StarterGui").unwrap();
            let b = dm.create("ScreenGui").unwrap();
            dm.set_parent(b, Some(gui)).unwrap();
            b
        };
        s.selection = vec![a, b];
        (s, a, b, target)
    }
    #[test]
    fn batch_paste_report() {
        let (mut s, _, _, target) = setup();
        s.copy_selection();
        s.selection = vec![target];
        s.paste(true);
        assert_eq!(s.dm.borrow().children(target).len(), 1);
        assert!(s
            .log
            .lines()
            .iter()
            .any(|l| l.text.contains("ScreenGui") && l.text.contains("Model")));
    }
    #[test]
    fn batch_group_move_report() {
        let (mut s, a, b, target) = setup();
        let original = s.dm.borrow().parent(b);
        s.group_selection("Model");
        assert_eq!(s.dm.borrow().parent(b), original);
        s.reparent(&[a, b], target);
        assert_eq!(s.dm.borrow().parent(a), Some(target));
        assert_eq!(s.dm.borrow().parent(b), original);
        assert!(
            s.log
                .lines()
                .iter()
                .filter(|l| l.text.contains("ScreenGui"))
                .count()
                >= 2
        );
    }
}
#[test]
fn prefs_insertion() {
    let mut s = EditorSession::new();
    s.insert_point = Vec3::splat(1.18);
    s.snap.move_step = 0.25;
    for (enabled, want) in [(false, 1.18), (true, 1.25)] {
        s.snap.move_on = enabled;
        s.insert("Part");
        let id = s.primary().unwrap();
        assert_eq!(
            s.dm.borrow().property(id, "Position"),
            Some(Variant::Vector3(Vector3::new(want, want, want)))
        );
    }
}

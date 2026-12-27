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
        let (created, warnings) = sentez_project::place::import_model(&mut dm, &json, ws).unwrap();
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
    s.duplicate_selection();
    assert_eq!(s.selection, selection);
    assert!(!s.dirty && !s.history.can_undo());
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
    assert!(s.insert_into("Part", lighting).is_some());
    let root = s.dm.borrow().root();
    assert!(s.insert_into("Part", root).is_none());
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
        assert_eq!(s.dm.borrow().children(target).len(), 2);
        s.undo();
        assert!(s.dm.borrow().children(target).is_empty());
    }
    #[test]
    fn batch_group_move_report() {
        let (mut s, a, b, target) = setup();
        s.group_selection("Model");
        let group = s.dm.borrow().parent(a);
        assert!(group.is_some());
        assert_eq!(s.dm.borrow().parent(b), group);
        s.reparent(&[a, b], target);
        assert_eq!(s.dm.borrow().parent(a), Some(target));
        assert_eq!(s.dm.borrow().parent(b), Some(target));
        s.undo();
        assert_eq!(s.dm.borrow().parent(b), group);
    }
}

#[test]
fn script_service_accepts_parts_through_all_tree_operations() {
    let mut s = EditorSession::new();
    let service =
        s.dm.borrow_mut()
            .get_service("ServerScriptService")
            .unwrap();
    let part = s.insert_into("Part", service).unwrap();
    s.selection = vec![part];
    s.copy_selection();
    let ws = workspace(&s);
    s.reparent(&[part], ws);
    assert!(s.can_drop(&[part], service));
    s.reparent(&[part], service);
    assert_eq!(s.dm.borrow().parent(part), Some(service));
    let before = s.dm.borrow().children(service).len();
    s.selection = vec![service];
    s.paste(true);
    assert_eq!(s.dm.borrow().children(service).len(), before + 1);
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

#[test]
fn delete_leaves_services_in_place() {
    use sentez_types::names;
    let mut s = EditorSession::new();
    let (workspace, part) = {
        let mut dm = s.dm.borrow_mut();
        let workspace = dm.get_service(names::Workspace).unwrap();
        let part = dm.create(names::Part).unwrap();
        dm.set_parent(part, Some(workspace)).unwrap();
        (workspace, part)
    };
    let root = s.dm.borrow().parent(workspace);
    s.selection = vec![workspace];
    s.delete_selection();
    assert_eq!(s.dm.borrow().parent(workspace), root);
    assert_eq!(s.selection, [workspace]);

    s.selection = vec![workspace, part];
    s.delete_selection();
    assert_eq!(s.dm.borrow().parent(workspace), root);
    assert_eq!(s.dm.borrow().parent(part), None);
}

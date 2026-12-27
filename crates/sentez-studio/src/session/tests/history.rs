use super::*;

#[test]
pub(super) fn metadata_history() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("meta.snplace");
    let mut s = EditorSession::new();
    s.insert("Part");
    let id = s.primary().unwrap();
    s.save_to(path.clone()).unwrap();
    let rev = s.dm.borrow().revision();
    s.edit("tag", None, |dm| dm.add_tag(id, "one"));
    assert_ne!(rev, s.dm.borrow().revision());
    assert!(s.dirty);
    s.undo();
    assert!(!s.dm.borrow().has_tag(id, "one") && !s.dirty);
    s.redo();
    assert!(s.dm.borrow().has_tag(id, "one"));
    s.edit("attribute", None, |dm| {
        dm.set_attribute(id, "flag", Some(Variant::Bool(false)))
    });
    s.undo();
    assert!(s.dm.borrow().attribute(id, "flag").is_none());
    s.redo();
    s.edit("change", None, |dm| {
        dm.remove_tag(id, "one");
        dm.add_tag(id, "two");
        dm.set_attribute(id, "flag", Some(Variant::Bool(true)));
    });
    s.undo();
    assert!(s.dm.borrow().has_tag(id, "one"));
    assert_eq!(
        s.dm.borrow().attribute(id, "flag"),
        Some(&Variant::Bool(false))
    );
    s.redo();
    s.save_to(path.clone()).unwrap();
    let rev = s.dm.borrow().revision();
    s.edit("noop", None, |dm| {
        dm.remove_tag(id, "one");
        dm.add_tag(id, "two");
        dm.set_attribute(id, "flag", Some(Variant::Bool(true)));
    });
    assert!(!s.dirty);
    assert_eq!(rev, s.dm.borrow().revision());
    s.edit("remove", None, |dm| {
        dm.remove_tag(id, "two");
        dm.set_attribute(id, "flag", None);
    });
    s.undo();
    assert!(!s.dirty && s.dm.borrow().has_tag(id, "two"));
    assert_eq!(
        s.dm.borrow().attribute(id, "flag"),
        Some(&Variant::Bool(true))
    );
    s.redo();
    assert!(s.dirty && !s.dm.borrow().has_tag(id, "two"));
    assert!(s.dm.borrow().attribute(id, "flag").is_none());
    s.open(path);
    let dm = s.dm.borrow();
    let loaded = dm.tagged("two")[0];
    assert_eq!(dm.attribute(loaded, "flag"), Some(&Variant::Bool(true)));
}

#[test]
pub(super) fn save_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = EditorSession::new();
    s.insert("Part");
    let id = s.primary().unwrap();
    let start = Instant::now();
    let rename = |s: &mut EditorSession, value: &str, time| {
        s.edit_at(
            "Name",
            Some("Name".into()),
            |dm| dm.set_property(id, "Name", Variant::String(value.into())),
            time,
        )
        .unwrap();
    };
    rename(&mut s, "A", start);
    rename(&mut s, "B", start);
    s.save_to(dir.path().join("saved.snplace")).unwrap();
    assert!(!s.dirty);
    rename(&mut s, "C", start + std::time::Duration::from_millis(100));
    s.undo();
    assert_eq!(s.dm.borrow().name(id), "B");
    assert!(!s.dirty);
    s.redo();
    assert_eq!(s.dm.borrow().name(id), "C");
    assert!(s.dirty);
}

#[test]
pub(super) fn preserved_reference_survives_rename_but_blocks_missing_target() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("links.snplace");
    std::fs::write(&source, r#"{"format":"sentez-engine-place","version":1,"api_version":"test","children":[{"class":"Folder","key":7,"props":{"FutureLink":{"Ref":9}}},{"class":"Folder","key":9}]}"#).unwrap();
    let mut s = EditorSession::new();
    s.open(source.clone());
    let roots = |s: &EditorSession| {
        let dm = s.dm.borrow();
        dm.children(dm.root()).to_vec()
    };
    s.rename(roots(&s)[1], "Target");
    s.save_to(source.clone()).unwrap();
    let saved = std::fs::read(&source).unwrap();
    s.open(source.clone());
    let ids = roots(&s);
    assert_eq!(s.dm.borrow().name(ids[1]), "Target");
    assert_eq!(
        s.dm.borrow().instance(ids[0]).unwrap().preserved.props["FutureLink"],
        Variant::Ref(Some(ids[1]))
    );
    s.dm.borrow_mut().destroy(ids[1]);
    assert!(matches!(
        s.save_to(source.clone()),
        Err(SaveError::Protected)
    ));
    assert_eq!(std::fs::read(source).unwrap(), saved);
}

#[test]
pub(super) fn failed_save_keeps_dirty_and_path() {
    let dir = tempfile::tempdir().unwrap();
    let mut s = EditorSession::new();
    let original = dir.path().join("original.snplace");
    s.save_to(original.clone()).unwrap();
    s.insert("Part");
    assert!(s.dirty);
    s.save_to(dir.path().to_owned()).unwrap_err();
    assert!(s.dirty);
    assert_eq!(s.path, Some(original));
}

#[test]
pub(super) fn insert_undo_and_script_source() {
    let mut s = EditorSession::new();
    let before = s.dm.borrow().len();
    s.insert("Part");
    s.insert("Script");
    assert_eq!(s.dm.borrow().len(), before + 2);
    let script = s.primary().unwrap();
    let src = s.dm.borrow().property(script, "Source");
    assert_eq!(src, Some(Variant::String("print(\"Hello world!\")".into())));
    s.set_property(script, "Source", Variant::String("print(1)".into()));
    s.undo();
    s.undo();
    s.undo();
    s.prune();
    assert!(s.dm.borrow().find_service("Workspace").is_some());
}

#[test]
fn changing_only_the_selection_keeps_redo() {
    let mut s = EditorSession::new();
    s.insert("Part");
    let part = s.primary().unwrap();
    s.rename(part, "Renamed");
    s.undo();
    s.commit_box(Vec::new());
    assert!(s.history.can_redo(), "selection must not drop redo");
    // The selection itself stays undoable, and the redo survives that round trip.
    s.undo();
    assert_eq!(s.selection, [part]);
    s.redo();
    assert!(s.selection.is_empty());
    s.redo();
    assert_eq!(s.dm.borrow().name(part), "Renamed");
}

#[test]
fn a_new_selection_drops_only_the_undone_selection() {
    let mut s = EditorSession::new();
    s.insert("Part");
    let part = s.primary().unwrap();
    s.rename(part, "Renamed");
    s.commit_box(Vec::new());
    s.undo();
    s.undo();
    let root = s.dm.borrow().root();
    s.commit_box(vec![part, root]);
    s.redo();
    assert_eq!(s.dm.borrow().name(part), "Renamed");
    assert!(!s.history.can_redo(), "the stale selection step is gone");
}

#[test]
fn replacing_a_character_preserves_both_rigs_across_undo_and_redo() {
    let mut s = EditorSession::new();
    let service = &sentez_dom::starters::CONFIG.service;
    let parent = s.dm.borrow_mut().get_service(service).unwrap();
    let name = &sentez_dom::character::CONFIG.starter_character;
    let current = |s: &EditorSession| {
        s.dm.borrow().find_first_child(parent, name, false).unwrap()
    };
    s.use_block_character(parent);
    let first = current(&s);
    let children = s.dm.borrow().descendants(first);
    assert!(!children.is_empty());
    s.history.clear();
    s.use_block_character(parent);
    let second = current(&s);
    assert_ne!(first, second);
    assert!(!s.dm.borrow().is_in_game(first));
    s.undo();
    assert_eq!(current(&s), first);
    assert_eq!(s.dm.borrow().descendants(first), children);
    assert!(!s.dm.borrow().is_in_game(second));
    assert!(!s.history.can_undo());
    s.redo();
    assert_eq!(current(&s), second);
    assert!(!s.dm.borrow().is_in_game(first));
}

#[test]
fn revision_moves_on_mutation_and_not_on_reads_or_untracked_writes() {
    let mut dm = dm();
    let ws = dm.find_service("Workspace").unwrap();
    let r0 = dm.revision();
    let _ = dm.property(ws, "Name");
    assert_eq!(dm.revision(), r0);
    let part = dm.create("Part").unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    let r1 = dm.revision();
    let hierarchy = dm.hierarchy_revision();
    assert_ne!(hierarchy, r0);
    assert_ne!(r1, r0);
    dm.untracked(|d| {
        d.set_property(part, "Name", sentez_types::Variant::String("x".into()))
            .unwrap()
    });
    assert_eq!(dm.revision(), r1);
    assert_eq!(dm.hierarchy_revision(), hierarchy);
    let copy = dm.clone();
    dm.set_property(part, "Name", sentez_types::Variant::String("y".into()))
        .unwrap();
    assert_ne!(dm.revision(), copy.revision());
}

use super::*;
use crate::History;

fn dm() -> DataModel {
    DataModel::new(sentez_reflection::embedded())
}

#[test]
fn child_events_record_the_ancestor_chain_of_the_moment() {
    use crate::DomEvent;
    let mut dm = dm();
    let ws = dm.find_service("Workspace").unwrap();
    let root = dm.parent(ws).unwrap();
    let a = dm.create("Folder").unwrap();
    let b = dm.create("Folder").unwrap();
    let child = dm.create("Part").unwrap();
    dm.set_parent(a, Some(ws)).unwrap();
    dm.set_parent(b, Some(root)).unwrap();
    dm.drain_events();
    dm.set_parent(child, Some(a)).unwrap();
    dm.set_parent(a, Some(b)).unwrap();
    let chains: Vec<_> = dm
        .drain_events()
        .into_iter()
        .filter_map(|e| match e {
            DomEvent::ChildAdded {
                child: c,
                ancestors,
                ..
            } if c == child => Some(("add", ancestors)),
            DomEvent::ChildRemoved {
                child: c,
                ancestors,
                ..
            } if c == a => Some(("remove", ancestors)),
            _ => None,
        })
        .collect();
    assert_eq!(chains[0], ("add", vec![a, ws, root]));
    assert_eq!(chains[1], ("remove", vec![ws, root]));
}

#[test]
fn default_place_has_workspace() {
    let mut d = dm();
    let ws = d.get_service("Workspace").unwrap();
    assert_eq!(d.parent(ws), Some(d.root()));
    assert!(d.find_service("StarterPlayer").is_some());
}

#[test]
fn create_parent_and_find() {
    let mut d = dm();
    let ws = d.get_service("Workspace").unwrap();
    let p = d.create("Part").unwrap();
    d.set_property(p, "Name", Variant::String("Brick".into()))
        .unwrap();
    d.set_parent(p, Some(ws)).unwrap();
    assert_eq!(d.find_first_child(ws, "Brick", false), Some(p));
    assert_eq!(d.full_name(p), "Workspace.Brick");
    assert!(d.create("Workspace").is_err());
}

#[test]
fn type_errors_and_read_only() {
    let mut d = dm();
    let p = d.create("Part").unwrap();
    assert!(d
        .set_property(p, "Anchored", Variant::String("x".into()))
        .is_err());
    assert!(d
        .set_property(p, "ClassName", Variant::String("x".into()))
        .is_err());
    assert!(d.set_property(p, "Anchored", Variant::Bool(true)).is_ok());
}

#[test]
fn tag_membership_survives_undo_and_subtree_cloning() {
    let mut d = dm();
    let mut history = History::default();
    let ws = d.find_service(sentez_types::names::Workspace).unwrap();
    let group = d.create(sentez_types::names::Folder).unwrap();
    let item = d.create(sentez_types::names::Folder).unwrap();
    d.set_parent(item, Some(group)).unwrap();
    d.add_tag(item, "target");
    assert!(d.all_tags().is_empty());

    d.begin_recording();
    d.set_parent(group, Some(ws)).unwrap();
    history.commit("Attach", d.end_recording());
    assert_eq!(d.tagged("target"), [item]);
    history.undo(&mut d);
    assert!(d.tagged("target").is_empty());
    history.redo(&mut d);
    let copy = d.clone_instance(group).unwrap();
    assert_eq!(d.tagged("target"), [item]);
    d.set_parent(copy, Some(ws)).unwrap();
    assert_eq!(d.tagged("target"), [item, d.children(copy)[0]]);
    d.destroy(group);
    assert_eq!(d.tagged("target"), [d.children(copy)[0]]);
    d.destroy(copy);
    assert!(d.all_tags().is_empty());
}

#[test]
fn undo_redo_roundtrip() {
    let mut d = dm();
    let mut h = History::default();
    let p = d.create("Part").unwrap();
    d.begin_recording();
    d.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
    h.commit("Anchor", d.end_recording());
    assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(true)));
    h.undo(&mut d);
    assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(false)));
    h.redo(&mut d);
    assert_eq!(d.property(p, "Anchored"), Some(Variant::Bool(true)));
}

#[test]
fn clone_is_deep_and_cycles_rejected() {
    let mut d = dm();
    let m = d.create("Model").unwrap();
    let p = d.create("Part").unwrap();
    d.set_parent(p, Some(m)).unwrap();
    let c = d.clone_instance(m).unwrap();
    assert_ne!(c, m);
    assert_eq!(d.children(c).len(), 1);
    assert!(d.set_parent(m, Some(p)).is_err());
}

#[test]
fn property_journal_reports_sets_and_gives_up_on_anything_else() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let a = dm.create("Part").unwrap();
    let b = dm.create("Part").unwrap();
    dm.set_parent(a, Some(ws)).unwrap();
    dm.set_parent(b, Some(ws)).unwrap();
    let from = dm.revision();
    assert_eq!(dm.property_changes_since(from), Some(vec![]));
    dm.set_property(b, "Anchored", Variant::Bool(true)).unwrap();
    dm.set_property(a, "Anchored", Variant::Bool(true)).unwrap();
    dm.set_property(b, "Transparency", Variant::Float(0.5))
        .unwrap();
    let mut want = vec![a, b];
    want.sort_unstable();
    assert_eq!(dm.property_changes_since(from), Some(want));
    let copy = dm.clone();
    assert!(copy.property_changes_since(from).is_some());
    dm.untracked(|dm| {
        dm.set_property(a, "Transparency", Variant::Float(0.2))
            .unwrap()
    });
    assert_eq!(dm.property_changes_since(dm.revision()), Some(vec![]));
    let mid = dm.revision();
    dm.set_attribute(a, "k", Some(Variant::Float(1.0)));
    assert_eq!(dm.property_changes_since(from), None);
    assert_eq!(dm.property_changes_since(mid), None);
    assert_eq!(dm.property_changes_since(u64::MAX), None);
    let later = dm.revision();
    dm.set_parent(a, None).unwrap();
    assert_eq!(dm.property_changes_since(later), None);
    assert_eq!(
        dm.changes_since(later),
        Some(Changes {
            properties: vec![],
            structure: vec![a]
        })
    );
}

#[test]
fn property_journal_forgets_old_revisions_instead_of_growing() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let a = dm.create("Part").unwrap();
    dm.set_parent(a, Some(ws)).unwrap();
    let from = dm.revision();
    for i in 0..2000 {
        dm.set_property(a, "Transparency", Variant::Float(f64::from(i % 7) / 10.0))
            .unwrap();
    }
    assert_eq!(dm.property_changes_since(from), None);
    let recent = dm.revision();
    dm.set_property(a, "Anchored", Variant::Bool(true)).unwrap();
    assert_eq!(dm.property_changes_since(recent), Some(vec![a]));
}

#[test]
fn motion_preserves_signals_and_does_not_invalidate_tree_readers() {
    use sentez_types::{CFrame, Vector3};
    let mut dm = dm();
    let part = dm.create("Part").unwrap();
    dm.discard_pending_events();
    let revision = dm.revision();
    let v = Vector3::new(1., 2., 3.);
    dm.write_motion(part, Some(CFrame::from_position(v)), Some(v), Some(v));
    assert_eq!(dm.drain_events().len(), 3);
    assert_eq!(dm.property_changes_since(revision), Some(vec![part]));
    assert!(dm.structure_preserved_since(revision, |_| false));
    let ws = dm.find_service("Workspace").unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    assert!(!dm.structure_preserved_since(revision, |_| false));
}

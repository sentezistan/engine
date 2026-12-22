use sentez_dom::{DataModel, History};

fn parts(
    dm: &mut DataModel,
    parent: sentez_types::InstanceId,
    n: usize,
) -> Vec<sentez_types::InstanceId> {
    (0..n)
        .map(|_| {
            let p = dm.create("Part").unwrap();
            dm.set_parent(p, Some(parent)).unwrap();
            p
        })
        .collect()
}

#[test]
fn undo_of_a_delete_restores_sibling_order() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let ids = parts(&mut dm, ws, 3);
    let before = dm.children(ws).to_vec();
    let mut h = History::default();
    dm.begin_recording();
    dm.set_parent(ids[0], None).unwrap();
    h.commit("Delete", dm.end_recording());
    assert!(h.undo(&mut dm));
    assert_eq!(dm.children(ws), before);
}

#[test]
fn undo_of_a_reparent_restores_sibling_order() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let m = dm.create("Model").unwrap();
    dm.set_parent(m, Some(ws)).unwrap();
    let ids = parts(&mut dm, ws, 3);
    let before = dm.children(ws).to_vec();
    let mut h = History::default();
    dm.begin_recording();
    dm.set_parent(ids[0], Some(m)).unwrap();
    h.commit("Move", dm.end_recording());
    assert!(h.undo(&mut dm));
    assert_eq!(dm.children(ws), before);
}

#[test]
fn redo_and_repeated_undo_keep_sibling_order() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let ids = parts(&mut dm, ws, 4);
    let before = dm.children(ws).to_vec();
    let mut h = History::default();
    dm.begin_recording();
    dm.set_parent(ids[1], None).unwrap();
    dm.set_parent(ids[2], None).unwrap();
    h.commit("Delete", dm.end_recording());
    let after = dm.children(ws).to_vec();
    for _ in 0..2 {
        assert!(h.undo(&mut dm));
        assert_eq!(dm.children(ws), before);
        assert!(h.redo(&mut dm));
        assert_eq!(dm.children(ws), after);
    }
}

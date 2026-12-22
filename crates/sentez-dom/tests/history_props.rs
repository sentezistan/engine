use sentez_dom::{DataModel, History};
use sentez_types::Variant;

fn assigned(dm: &DataModel, id: sentez_types::InstanceId, name: &str) -> bool {
    dm.instance(id).unwrap().props.contains_key(name)
}

#[test]
fn undo_of_a_first_assignment_leaves_the_property_unassigned() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let part = dm.create("Part").unwrap();
    let default = dm.property(part, "Transparency").unwrap();
    let mut h = History::default();
    dm.begin_recording();
    dm.set_property(part, "Transparency", Variant::Float(0.5))
        .unwrap();
    h.commit("Set", dm.end_recording());
    assert!(assigned(&dm, part, "Transparency"));
    assert!(h.undo(&mut dm));
    assert!(!assigned(&dm, part, "Transparency"));
    assert_eq!(dm.property(part, "Transparency"), Some(default));
    assert!(h.redo(&mut dm));
    assert_eq!(dm.property(part, "Transparency"), Some(Variant::Float(0.5)));
    assert!(h.undo(&mut dm));
    assert!(!assigned(&dm, part, "Transparency"));
}

#[test]
fn undo_of_a_second_assignment_restores_the_earlier_explicit_value() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let part = dm.create("Part").unwrap();
    dm.set_property(part, "Transparency", Variant::Float(0.25))
        .unwrap();
    let mut h = History::default();
    dm.begin_recording();
    dm.set_property(part, "Transparency", Variant::Float(0.75))
        .unwrap();
    h.commit("Set", dm.end_recording());
    assert!(h.undo(&mut dm));
    assert_eq!(
        dm.property(part, "Transparency"),
        Some(Variant::Float(0.25))
    );
    assert!(assigned(&dm, part, "Transparency"));
}

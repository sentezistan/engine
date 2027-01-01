use super::*;
use sentez_types::{CFrame, Vector3};

fn setup() -> (EditorSession, InstanceId, InstanceId, InstanceId) {
    let mut s = EditorSession::new();
    let ws = s.dm.borrow().find_service(n::Workspace).unwrap();
    let a = s.insert_into(n::Model, ws).unwrap();
    s.insert_into(n::Part, a).unwrap();
    s.insert_into(n::Part, a).unwrap();
    s.prefab_command(a, Command::Create);
    let asset = s.primary().unwrap();
    let template = prefab::template(&s.dm.borrow(), asset).unwrap();
    s.prefab_command(asset, Command::Instantiate);
    let b = s.primary().unwrap();
    assert_ne!(a, b);
    (s, a, b, template)
}

#[test]
fn same_named_children_follow_source_and_preserve_placement_and_overrides() {
    let (mut s, a, b, template) = setup();
    let [first, other, source] = [a, b, template].map(|root| s.dm.borrow().children(root)[1]);
    let pose = Variant::CFrame(CFrame::from_position(Vector3::new(12., 3., 5.)));
    s.set_property(first, n::CFrame, pose.clone());
    s.set_property(first, n::Transparency, Variant::Float(0.25));
    s.set_property(source, n::Transparency, Variant::Float(0.5));
    let opacity = |id| s.dm.borrow().property(id, n::Transparency);
    assert_eq!(opacity(first), Some(Variant::Float(0.25)));
    assert_eq!(opacity(other), Some(Variant::Float(0.5)));
    assert_eq!(opacity(s.dm.borrow().children(b)[0]), Some(Variant::Float(0.)));
    s.prefab_command(first, Command::Apply);
    assert_eq!(s.dm.borrow().property(other, n::Transparency), Some(Variant::Float(0.25)));
    s.undo();
    assert_eq!(s.dm.borrow().property(source, n::Transparency), Some(Variant::Float(0.5)));
    assert_eq!(s.dm.borrow().property(other, n::Transparency), Some(Variant::Float(0.5)));
    s.redo();
    s.set_property(first, n::Transparency, Variant::Float(0.75));
    s.prefab_command(a, Command::Revert);
    assert_eq!(s.dm.borrow().property(first, n::Transparency), Some(Variant::Float(0.25)));
    assert_eq!(s.dm.borrow().property(first, n::CFrame), Some(pose));
    s.prefab_command(a, Command::Unpack);
    assert!(prefab::source(&s.dm.borrow(), first).is_none());
    s.undo();
    assert_eq!(prefab::source(&s.dm.borrow(), first), Some(source));
}

#[test]
fn links_remap_after_reload_and_conflicts_leave_objects_untouched() {
    let (mut s, a, _, template) = setup();
    let json = sentez_project::place::to_json(&s.dm.borrow()).unwrap();
    let (loaded, warnings) = sentez_project::place::from_json(sentez_reflection::embedded(), &json).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let ws = loaded.find_service(n::Workspace).unwrap();
    let count = loaded.children(ws).iter().filter(|&&id| Links::read(&loaded, id).is_ok()).count();
    assert_eq!(count, 2);
    s.insert_into(n::Part, template).unwrap();
    let revision = s.dm.borrow().revision();
    s.prefab_command(a, Command::Revert);
    assert_eq!(revision, s.dm.borrow().revision());
    assert_eq!(s.dm.borrow().children(a).len(), 2);
}

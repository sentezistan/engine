use super::*;
use sentez_project::place;
use sentez_types::names;

#[test]
fn action_map_is_undoable_and_roundtrips_with_the_place() {
    use sentez_dom::input_actions::{ActionMap, DEVICES};
    let db = sentez_reflection::embedded();
    let mut session = EditorSession::new();
    let mut map = ActionMap::default();
    assert_eq!(ActionMap::read(&session.dm.borrow()).unwrap(), map);
    for name in DEVICES.keyboard.iter().chain(DEVICES.buttons.keys()) {
        assert!(db.enum_info("KeyCode").unwrap().by_name(name).is_some(), "{name}");
    }
    for name in DEVICES.mouse.iter().chain([&DEVICES.controller]) {
        assert!(db.enum_info("UserInputType").unwrap().by_name(name).is_some());
    }
    map.bind("Play", "E", "Use").unwrap();
    map.bind("Menu", "E", "Accept").unwrap();
    assert!(map.bind("Menu", "FakeKey", "Accept").is_err());
    session.try_edit("bindings", |dm| map.write(dm)).unwrap();
    assert!(session.dirty);
    session.undo();
    assert_eq!(ActionMap::read(&session.dm.borrow()).unwrap(), ActionMap::default());
    session.redo();
    assert_eq!(ActionMap::read(&session.dm.borrow()).unwrap(), map);
    let json = place::to_json(&session.dm.borrow()).unwrap();
    let (dm, _) = place::from_json(db, &json).unwrap();
    assert_eq!(ActionMap::read(&dm).unwrap(), map);
}

#[test]
fn settings_match_live_service_properties_and_defaults() {
    let session = EditorSession::new();
    let dm = session.dm.borrow();
    for group in &project_settings().group {
        let id = dm.find_service(&group.service).unwrap();
        for field in &group.fields {
            let current = dm.property(id, &field.key).unwrap();
            let default = dm.db().default_value(&group.service, &field.key).unwrap();
            assert!(matches!(
                (current, default),
                (Variant::Float(_), Variant::Float(_)) | (Variant::Bool(_), Variant::Bool(_))
            ));
        }
    }
}

#[test]
fn project_edits_are_undoable_and_survive_reopening() {
    let mut session = EditorSession::new();
    let id = session.dm.borrow().find_service(names::Workspace).unwrap();
    let before = session.dm.borrow().property(id, names::Gravity);
    let value = Variant::Float(42.);
    session.set_property(id, names::Gravity, value.clone());
    assert!(session.dirty);
    session.undo();
    assert_eq!(session.dm.borrow().property(id, names::Gravity), before);
    session.redo();
    let json = place::to_json(&session.dm.borrow()).unwrap();
    let (dm, _) = place::from_json(sentez_reflection::embedded(), &json).unwrap();
    let workspace = dm.find_service(names::Workspace).unwrap();
    assert_eq!(dm.property(workspace, names::Gravity), Some(value));
}

#[test]
fn file_menu_opens_project_settings_independently_of_preferences() {
    let mut app = StudioApp::new(None);
    app.run_action("file.project_settings");
    let ctx = egui::Context::default();
    let _ = ctx.run(Default::default(), |ctx| app.project_settings_dialog(ctx));
    assert!(app.project_settings_open);
    assert!(app.settings.is_none());
}

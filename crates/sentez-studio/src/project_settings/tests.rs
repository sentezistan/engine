use super::*;
use sentez_project::place;
use sentez_types::names;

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

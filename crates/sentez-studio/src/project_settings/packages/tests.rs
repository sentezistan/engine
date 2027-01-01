use super::*;
use crate::config::project_settings::project_settings;
use sentez_types::names as n;

#[test]
fn review_checks_limits_and_syntax_without_evaluating_the_module() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("test.snpkg");
    let input = |code: &str| format!("name='MathKit'\nversion='1.0.0'\n[modules]\nMain='{code}'");
    std::fs::write(&file, input("if true then")).unwrap();
    assert!(read(vec![file.clone()], 1024).is_err());
    std::fs::write(&file, input("error(123)")).unwrap();
    assert!(read(vec![file.clone()], 10).is_err());
    let labels = &project_settings().packages;
    assert!(labels.requirement("MathKit", "^1").contains("MathKit ^1"));
    let mut state = State {
        selected: read(vec![file], labels.limit_bytes).unwrap(),
        ..State::default()
    };
    let mut session = EditorSession::new();
    commit(&mut session, labels, &state).unwrap();
    let installed = packages::inventory(&session.dm.borrow()).unwrap();
    let root = installed["MathKit"].id;
    let module = session.dm.borrow().children(root)[0];
    assert!(session.dm.borrow().is_a(module, n::ModuleScript));
    session.undo();
    assert!(packages::inventory(&session.dm.borrow()).unwrap().is_empty());
    session.redo();
    state.inventory = Some((session.dm.borrow().revision(), installed));
    state.remove = Some("MathKit".into());
    state.selected.clear();
    session.open_scripts.push(module);
    assert!(commit(&mut session, labels, &state).is_err());
    session.open_scripts.clear();
    commit(&mut session, labels, &state).unwrap();
    assert!(!session.dm.borrow().is_in_game(module));
    session.undo();
    assert!(session.dm.borrow().is_in_game(module));
}

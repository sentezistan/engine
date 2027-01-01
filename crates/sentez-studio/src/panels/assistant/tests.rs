use super::*;
use sentez_types::{names as n, Variant};
use serde_json::json;

fn plan(operations: serde_json::Value) -> Plan {
    Plan::parse(&json!({"message":"Ready","operations":operations}).to_string()).unwrap()
}

#[test]
fn documented_scene_and_script_apply_as_one_step() {
    let mut s = EditorSession::new();
    let example = include_str!("../../../../../docs/ASSISTANT.md")
        .split("```json")
        .nth(2)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let proposal = Plan::parse(example).unwrap();
    Snapshot::new(&s, false).apply(&mut s, &proposal).unwrap();
    let [model, part, script] = s.selection[..] else {
        panic!("expected three instances")
    };
    {
        let dm = s.dm.borrow();
        assert_eq!(dm.parent(part), Some(model));
        assert_eq!(dm.name(part), "Floor");
        assert_eq!(dm.property(part, n::Anchored), Some(Variant::Bool(true)));
        assert_eq!(dm.parent(script), dm.find_service(n::ServerScriptService));
        assert!(s.open_scripts.contains(&script));
    }
    s.undo();
    assert!(!s.dm.borrow().is_in_game(model));
    assert!(!s.dm.borrow().is_in_game(script));
    s.redo();
    assert_eq!(s.dm.borrow().parent(part), Some(model));
}

#[test]
fn syntax_error_rolls_back_every_prior_change() {
    let mut s = EditorSession::new();
    let snapshot = Snapshot::new(&s, false);
    let p = plan(json!([
        {"op":"create","id":"block","class":"Part","parent":"Workspace"},
        {"op":"create","id":"logic","class":"Script","parent":"block","properties":{"Source":"local ="}}]));
    let error = snapshot.apply(&mut s, &p).unwrap_err();
    assert!(error.contains("Source"), "{error}");
    assert!(snapshot == Snapshot::new(&s, false));
}

#[test]
fn selection_edits_require_current_target_and_source_consent() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let id = s.primary().unwrap();
    let p = plan(json!([{"op":"set","target":0,"properties":{"Source":"print(42)"}}]));
    let before = Snapshot::new(&s, false);
    let messages = context::messages(&s, &before, true, &[], "go");
    let data: serde_json::Value =
        serde_json::from_str(messages.last().unwrap()["content"].as_str().unwrap()).unwrap();
    assert!(data["selection"][0].get("Source").is_none());
    assert!(before.apply(&mut s, &p).is_err());
    let consent = Snapshot::new(&s, true);
    consent.apply(&mut s, &p).unwrap();
    assert_eq!(
        s.dm.borrow().property(id, n::Source),
        Some(Variant::String("print(42)".into()))
    );
    assert!(consent.apply(&mut s, &p).is_err());
    let changed = Snapshot::new(&s, true);
    s.clear_selection();
    assert!(changed.apply(&mut s, &p).is_err());
}

#[test]
fn rejects_unknown_actions_and_incomplete_completions() {
    assert!(Plan::parse(r#"{"message":"ok","operations":[{"op":"run"}]}"#).is_err());
    assert!(Plan::parse(r#"{"message":"ok","extra":true}"#).is_err());
    assert_eq!(
        provider::decode(br#"{"choices":[{"message":{"content":"ok"}}]}"#).as_deref(),
        Some("ok")
    );
    assert!(provider::decode(
        br#"{"choices":[{"finish_reason":"length","message":{"content":"ok"}}]}"#
    )
    .is_none());
}

#[test]
fn provider_uses_https_or_loopback_and_rejects_header_injection() {
    let mut provider = Provider {
        model: "model".into(),
        ..Default::default()
    };
    for base in [
        "http://127.0.0.1:1234/v1",
        "https://example.org/v1/chat/completions",
    ] {
        provider.base = base.into();
        assert!(provider.request(vec![]).is_ok());
    }
    for base in [
        "http://example.org",
        "https://user:pass@example.org",
        "file:///tmp",
        "https://example.org/?key=1",
    ] {
        provider.base = base.into();
        assert!(provider.request(vec![]).is_err());
    }
    provider.base = "https://example.org/v1".into();
    provider.key = "key\r\nInjected: true".into();
    assert!(provider.request(vec![]).is_err());
}

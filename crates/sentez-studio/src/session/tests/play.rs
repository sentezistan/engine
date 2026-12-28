use super::*;

#[test]
#[ignore = "manual repeated Play/Stop resource check"]
fn repeated_play_drops_runtime_references_and_restores_the_scene() {
    let mut s = EditorSession::new();
    script_with(&mut s,"game:GetService('RunService').Heartbeat:Connect(function() end)\nInstance.new('Part').Parent=workspace");
    let count = s.dm.borrow().len();
    let refs = std::rc::Rc::strong_count(&s.dm);
    for cycle in 0..100 {
        s.play();
        assert!(s.is_playing());
        s.tick(0.016);
        s.stop();
        assert_eq!(s.dm.borrow().len(), count, "cycle {cycle}");
        assert_eq!(std::rc::Rc::strong_count(&s.dm), refs, "cycle {cycle}");
    }
}

#[test]
pub(super) fn play_runs_scripts_and_stop_restores() {
    let mut s = EditorSession::new();
    s.insert("Script");
    let script = s.primary().unwrap();
    s.set_property(
        script,
        "Source",
        Variant::String(
            "local p = Instance.new('Part'); p.Name='Spawned'; p.Parent = workspace; print('hi')"
                .into(),
        ),
    );
    let n = s.dm.borrow().len();
    s.play();
    s.tick(0.016);
    assert!(s.dm.borrow().len() > n);
    assert!(s.log.lines().iter().any(|l| l.text == "hi"));
    s.stop();
    assert_eq!(s.dm.borrow().len(), n);
}

#[test]
pub(super) fn stop_returns_the_scene_and_the_editor_state_exactly() {
    let mut s = EditorSession::new();
    s.insert("Part");
    let part = s.primary().unwrap();
    s.edit("Mark", None, |dm| {
        dm.set_attribute(part, "a", Some(Variant::Int(1)));
        dm.add_tag(part, "t");
    });
    script_with(
            &mut s,
            "local p = workspace:FindFirstChildOfClass('Part')\n\
             p.Name = 'X' p.Position = Vector3.new(1, 2, 3) p:SetAttribute('a', 2) p:RemoveTag('t')\n\
             Instance.new('Part').Parent = workspace\n\
             p:Destroy()\n\
             workspace.Gravity = 5\n\
             game:GetService('Lighting').Brightness = 9",
        );
    let json = |s: &EditorSession| sentez_project::place::to_json(&s.dm.borrow()).unwrap();
    let (before, dirty, selection, undo) = (
        json(&s),
        s.dirty,
        s.selection.clone(),
        s.history.undo_label().map(str::to_owned),
    );
    s.play();
    s.tick(0.016);
    s.stop();
    assert_eq!(json(&s), before);
    assert_eq!(s.dirty, dirty);
    assert_eq!(s.selection, selection);
    assert_eq!(s.history.undo_label().map(str::to_owned), undo);
}

#[test]
pub(super) fn play_simulates_physics_and_stop_restores_the_scene() {
    let mut s = EditorSession::new();
    s.insert("Part");
    let part = s.primary().unwrap();
    let start = Variant::CFrame(sentez_types::CFrame::from_position(
        sentez_types::Vector3::new(0.0, 50.0, 0.0),
    ));
    s.set_property(part, "CFrame", start.clone());
    s.set_property(part, "Anchored", Variant::Bool(false));
    s.tick(1.0);
    assert_eq!(
        s.dm.borrow().property(part, "CFrame"),
        Some(start.clone()),
        "no physics in edit mode"
    );
    s.play();
    for _ in 0..30 {
        s.tick(1.0 / 60.0);
    }
    let fallen =
        s.dm.borrow()
            .property(part, "CFrame")
            .unwrap()
            .as_cframe()
            .unwrap()
            .position
            .y;
    assert!(fallen < 45.0, "part fell during play, y = {fallen}");
    s.stop();
    assert_eq!(s.dm.borrow().property(part, "CFrame"), Some(start));
}

#[test]
pub(super) fn gameplay_overrides_and_stop_isolation() {
    let mut s = EditorSession::new();
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let id = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    sentez_dom::starters::insert(&mut s.dm.borrow_mut(), folder).unwrap();
    assert_eq!(
        Some(id),
        sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule")
    );
    s.set_property(
        id,
        "Source",
        Variant::String("print('custom controls'); return {}".into()),
    );
    s.select(id, false);
    s.open_script(id);
    let before = s.dm.borrow().len();
    s.play();
    assert!(s.is_playing());
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("custom controls")));
    s.selection.clear();
    s.open_scripts.clear();
    assert!(!s.history.can_undo());
    s.stop();
    assert_eq!(before, s.dm.borrow().len());
    assert_eq!(s.selection, [id]);
    assert_eq!(s.open_scripts, [id]);
    assert!(s.history.can_undo());
}

#[test]
pub(super) fn destroyed_selection_drops_during_play_and_returns_on_stop() {
    use sentez_types::names;
    let mut s = EditorSession::new();
    let part = {
        let mut dm = s.dm.borrow_mut();
        let p = dm.create(names::Part).unwrap();
        let ws = dm.get_service(names::Workspace).unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
        p
    };
    s.select(part, false);
    s.play();
    assert!(s.is_playing());
    s.dm.borrow_mut().destroy(part);
    s.prune();
    assert!(s.selection.is_empty());
    s.stop();
    assert_eq!(s.selection, vec![part]);
    assert!(s.dm.borrow().exists(part));
}

use super::*;

#[test]
fn metadata_history() {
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
fn save_boundary() {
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
fn preserved_reference_survives_rename_but_blocks_missing_target() {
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
fn failed_save_keeps_dirty_and_path() {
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
fn insert_undo_and_script_source() {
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
fn play_runs_scripts_and_stop_restores() {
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
fn stop_returns_the_scene_and_the_editor_state_exactly() {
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

fn script_with(s: &mut EditorSession, source: &str) -> InstanceId {
    s.insert("Script");
    let script = s.primary().unwrap();
    s.set_property(script, "Source", Variant::String(source.into()));
    script
}

fn has_line(s: &EditorSession, needle: &str) -> bool {
    s.log.lines().iter().any(|l| l.text.contains(needle))
}

#[test]
fn a_runaway_script_ends_play_and_the_next_play_is_clean() {
    let mut s = EditorSession::new();
    let script = script_with(&mut s, "_G.leak = 1 while true do end");
    let before = s.dm.borrow().len();
    s.play();
    assert!(!s.is_playing());
    assert!(has_line(&s, "Script timeout"));
    assert!(has_line(
        &s,
        "Play stopped: a script exceeded the execution time limit"
    ));
    assert_eq!(before, s.dm.borrow().len());
    s.set_property(
        script,
        "Source",
        Variant::String("print('fresh', _G.leak == nil)".into()),
    );
    s.play();
    s.tick(1. / 60.);
    assert!(s.is_playing());
    assert!(has_line(&s, "fresh true"));
    s.stop();
}

#[test]
fn play_reports_started_ok_and_failed_scripts_apart() {
    let mut s = EditorSession::new();
    script_with(&mut s, "print('fine')");
    script_with(&mut s, "error('broken start')");
    script_with(&mut s, "local = = 1");
    s.play();
    let summary = s
        .log
        .lines()
        .into_iter()
        .find(|l| l.text.starts_with("Scripts:"))
        .expect("start summary")
        .text;
    assert!(summary.contains("3 found") && summary.contains("2 started"));
    assert!(summary.contains("1 ran without error") && summary.contains("2 failed"));
    assert!(has_line(&s, "Scripts with errors:"));
    assert!(has_line(&s, "broken start"));
    s.stop();
}

#[test]
fn a_runaway_frame_handler_ends_play_from_tick() {
    let mut s = EditorSession::new();
    script_with(
        &mut s,
        "game:GetService('RunService').Heartbeat:Connect(function() while true do end end)",
    );
    s.play();
    assert!(s.is_playing());
    s.tick(1. / 60.);
    assert!(!s.is_playing());
    assert!(has_line(
        &s,
        "Play stopped: a script exceeded the execution time limit"
    ));
}

#[test]
fn a_memory_error_swallowed_by_pcall_still_ends_play() {
    let mut s = EditorSession::new();
    let shipped = sentez_luau::Budget::configured().unwrap();
    s.play_budget = Some(sentez_luau::Budget {
        memory_limit_mib: 24,
        time_limit_ms: shipped.time_limit_ms * 120,
        ..shipped
    });
    script_with(
        &mut s,
        "pcall(function() local t = {} while true do t[#t + 1] = {1, 2, 3, 4} end end)",
    );
    s.play();
    assert!(!s.is_playing());
    assert!(has_line(
        &s,
        "Play stopped: the script VM exceeded its memory limit"
    ));
}

#[test]
fn a_vm_cut_by_input_is_not_stepped_again_before_play_ends() {
    let mut s = EditorSession::new();
    script_with(
            &mut s,
            "local n = 0\n\
             game:GetService('RunService').Heartbeat:Connect(function() n += 1 print('beat', n) end)\n\
             game:GetService('UserInputService').InputBegan:Connect(function() while true do end end)",
        );
    s.play();
    s.tick(1. / 60.);
    let beats = |s: &EditorSession| {
        s.log
            .lines()
            .iter()
            .filter(|l| l.text.starts_with("beat"))
            .count()
    };
    assert_eq!(beats(&s), 1);
    let runtime = &s.play.as_ref().unwrap().runtime;
    runtime.input("Keyboard", "A", "Begin", 0., 0., 0.).unwrap();
    s.tick(1. / 60.);
    assert!(!s.is_playing());
    assert_eq!(beats(&s), 1, "the cut VM ran another frame");
}

#[test]
fn texture_edit_on_the_skinned_mesh_is_reported_and_a_plain_part_is_not() {
    let mut s = EditorSession::new();
    let (a, b) = {
        let mut dm = s.dm.borrow_mut();
        sentez_dom::character::mannequin(
            &mut dm,
            sentez_types::CFrame::from_position(sentez_types::Vector3::new(0.0, 0.0, 0.0)),
        )
        .unwrap()
    };
    let mesh = {
        let dm = s.dm.borrow();
        let mut all = dm.descendants(a);
        all.extend(dm.descendants(b));
        all.extend([a, b]);
        all.into_iter()
            .find(|&i| sentez_dom::character::skinned_mesh(&dm, i))
            .unwrap()
    };
    s.set_property(
        mesh,
        "TextureID",
        Variant::Content("rbxasset://x.png".into()),
    );
    let warnings = |s: &EditorSession| {
        s.log
            .lines()
            .into_iter()
            .filter(|l| l.kind == sentez_luau::LogKind::Warning)
            .map(|l| l.text)
            .collect::<Vec<_>>()
    };
    let first = warnings(&s);
    assert_eq!(first.len(), 1, "{first:?}");
    assert!(first[0].contains("TextureID") && first[0].contains("no effect"));
    s.set_property(mesh, "Transparency", Variant::Float(0.5));
    assert_eq!(warnings(&s).len(), 1, "Transparency is rendered");
}

#[test]
fn play_simulates_physics_and_stop_restores_the_scene() {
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
fn gameplay_overrides_and_stop_isolation() {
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
fn legacy_place_play_suggests_inserting_default_scripts() {
    let mut s = EditorSession::new();
    assert!(s.missing_defaults().is_empty());
    let folder = sentez_dom::starters::container(&s.dm.borrow(), false).unwrap();
    let module = sentez_dom::starters::existing(&s.dm.borrow(), folder, "PlayerModule").unwrap();
    s.dm.borrow_mut().destroy(module);
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
    s.play();
    s.tick(1. / 60.);
    assert!(s
        .log
        .lines()
        .iter()
        .any(|l| l.text.contains("Insert Default Player Scripts")));
    s.stop();
    assert_eq!(s.missing_defaults(), ["PlayerModule"]);
}

#[test]
fn destroyed_selection_drops_during_play_and_returns_on_stop() {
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

#[test]
fn empty_starter_player_stays_empty_across_save_and_two_plays() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("empty-starters.snplace");
    let mut s = EditorSession::new();
    s.edit("Clear starter content", None, |dm| {
        let sp = dm.find_service("StarterPlayer").unwrap();
        for child in dm.children(sp).to_vec() {
            dm.destroy(child);
        }
    });
    s.save_to(path.clone()).unwrap();
    s.open(path);
    for _ in 0..2 {
        s.play();
        assert!(s.is_playing());
        s.tick(1. / 60.);
        {
            let dm = s.dm.borrow();
            let sp = dm.find_service("StarterPlayer").unwrap();
            assert!(dm.children(sp).is_empty());
            let ws = dm.find_service("Workspace").unwrap();
            assert!(!dm.descendants(ws).iter().any(|id| dm.is_a(*id, "Humanoid")));
        }
        s.stop();
        let dm = s.dm.borrow();
        assert!(dm
            .children(dm.find_service("StarterPlayer").unwrap())
            .is_empty());
    }
}

#[test]
fn opening_an_old_place_adopts_defaults_once_and_deletions_stick() {
    use sentez_dom::starters;
    let db = sentez_reflection::embedded();
    let dir = std::env::temp_dir().join(format!("sentez-legacy-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("old.snplace");
    sentez_project::place::save(&sentez_dom::DataModel::new(db), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    let mut s = EditorSession::new();
    s.open(path.clone());
    let folder = starters::container(&s.dm.borrow(), false).unwrap();
    assert!(starters::missing(&s.dm.borrow(), folder).is_empty());
    assert_eq!(
        std::fs::read(&path).unwrap(),
        bytes,
        "opening writes nothing"
    );
    let scripts = s.dm.borrow().children(folder).to_vec();
    for id in scripts {
        s.dm.borrow_mut().destroy(id);
    }
    s.play();
    s.tick(1. / 60.);
    s.stop();
    assert!(s.dm.borrow().children(folder).is_empty());
    sentez_project::place::save(&s.dm.borrow(), &path).unwrap();
    s.open(path);
    let folder = starters::container(&s.dm.borrow(), false).unwrap();
    assert!(s.dm.borrow().children(folder).is_empty());
    std::fs::remove_dir_all(dir).ok();
}

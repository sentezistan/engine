use super::*;
use crate::session::EditorSession;

fn run(explorer: &mut Explorer, s: &mut EditorSession, ctx: &egui::Context) {
    let _ = ctx.run(egui::RawInput::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| explorer.show(ui, s));
    });
}

#[test]
fn f2_selects_the_name_and_escape_cancels_replacement() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    s.insert("Part");
    let id = s.primary().unwrap();
    let original = s.dm.borrow().name(id).to_owned();
    let mut explorer = Explorer::default();
    explorer.expand(s.dm.borrow().find_service("Workspace").unwrap());
    run(&mut explorer, &mut s, &ctx);
    explorer.focused = true;
    let press = |key| egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    };
    let frame = |explorer: &mut Explorer, s: &mut EditorSession, events| {
        let _ = ctx.run(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| explorer.show(ui, s));
            },
        );
    };
    frame(&mut explorer, &mut s, vec![press(egui::Key::F2)]);
    run(&mut explorer, &mut s, &ctx);
    frame(
        &mut explorer,
        &mut s,
        vec![egui::Event::Text("Replacement".into())],
    );
    assert_eq!(explorer.renaming.as_ref().unwrap().text, "Replacement");
    frame(&mut explorer, &mut s, vec![press(egui::Key::Escape)]);
    assert!(explorer.renaming.is_none());
    assert_eq!(s.dm.borrow().name(id), original);
}

#[test]
fn panel_draws_with_expanded_workspace_and_a_selection() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    explorer.expand(ws);
    s.selection = vec![ws];
    run(&mut explorer, &mut s, &ctx);
    run(&mut explorer, &mut s, &ctx);
}

#[test]
fn external_selection_is_revealed() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let model = s.insert_into("Model", ws).unwrap();
    let part = s.insert_into("Part", model).unwrap();
    run(&mut explorer, &mut s, &ctx);
    s.selection = vec![part];
    run(&mut explorer, &mut s, &ctx);
    assert!(explorer.expanded.contains(&ws) && explorer.expanded.contains(&model));
}

#[test]
fn actions_edit_the_session_through_undo_aware_calls() {
    let ctx = egui::Context::default();
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let part = s.insert_into("Part", ws).unwrap();
    s.selection = vec![part];
    explorer.apply(&ctx, &mut s, vec![TreeAction::Rename(part, "Floor".into())]);
    assert_eq!(s.dm.borrow().name(part), "Floor");
    explorer.apply(&ctx, &mut s, vec![TreeAction::Group("Model")]);
    let group = s.primary().unwrap();
    assert_eq!(s.dm.borrow().children(group), [part]);
    s.undo();
    s.undo();
    assert_eq!(s.dm.borrow().name(part), "Part");
    explorer.apply(&ctx, &mut s, vec![TreeAction::StartRename(part)]);
    assert!(explorer.renaming.is_some());
}

#[test]
fn insert_popup_inserts_the_picked_class_into_its_parent() {
    let ctx = egui::Context::default();
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    explorer.apply(
        &ctx,
        &mut s,
        vec![TreeAction::InsertPopup(ws, egui::pos2(10.0, 10.0))],
    );
    let popup = explorer.insert.as_ref().unwrap();
    assert_eq!(popup.parent, ws);
}

fn expanded_everything(
    dm: &sentez_dom::DataModel,
) -> std::collections::HashSet<sentez_types::InstanceId> {
    dm.descendants(dm.root()).into_iter().collect()
}

fn character_model(dm: &sentez_dom::DataModel) -> Option<sentez_types::InstanceId> {
    let ws = dm.find_service("Workspace")?;
    dm.children(ws)
        .iter()
        .copied()
        .find(|m| dm.is_a(*m, "Model") && dm.children(*m).iter().any(|c| dm.is_a(*c, "Humanoid")))
}

#[test]
fn playing_character_is_in_the_explorer_and_edit_has_none() {
    let mut s = EditorSession::new();
    assert!(
        character_model(&s.dm.borrow()).is_none(),
        "no character in Edit"
    );
    s.play();
    for _ in 0..30 {
        s.tick(1. / 60.);
    }
    let dm = s.dm.borrow();
    let model = character_model(&dm).expect("character Model under Workspace while playing");
    let rows = flatten::rows(&dm, &expanded_everything(&dm), "");
    let listed: std::collections::HashSet<_> = rows.iter().map(|r| r.id).collect();
    for id in dm.descendants(model).into_iter().chain([model]) {
        assert!(
            listed.contains(&id),
            "{} ({:?}) missing from Explorer",
            dm.name(id),
            dm.class(id)
        );
    }
    let classes: Vec<_> = dm
        .descendants(model)
        .iter()
        .filter_map(|i| dm.class(*i))
        .collect();
    for needed in ["Humanoid", "Animator", "Bone", "Part"] {
        assert!(classes.contains(&needed), "{needed} missing from character");
    }
    drop(dm);
    s.stop();
    assert!(
        character_model(&s.dm.borrow()).is_none(),
        "Stop removes the character"
    );
}

fn assert_every_draw_has_an_explorer_row(s: &EditorSession) -> (usize, usize) {
    let dm = s.dm.borrow();
    let scene = sentez_render::scene::extract(&dm);
    let listed: std::collections::HashSet<_> = flatten::rows(&dm, &expanded_everything(&dm), "")
        .iter()
        .map(|r| r.id)
        .collect();
    let ws = dm.find_service("Workspace").unwrap();
    let ids = scene
        .parts
        .iter()
        .map(|p| p.id)
        .chain(scene.proxies.iter().map(|p| p.id))
        .chain(scene.skinned.iter().map(|d| d.id));
    for id in ids {
        assert!(dm.is_a(id, "BasePart"), "drawn object is not a DOM part");
        assert!(!dm.is_a(id, "Terrain"));
        assert!(
            dm.is_descendant_of(id, ws),
            "{} is drawn outside Workspace",
            dm.name(id)
        );
        assert!(
            listed.contains(&id),
            "{} is drawn but not in Explorer",
            dm.name(id)
        );
    }
    for d in &scene.skinned {
        assert!(dm.is_a(d.id, "MeshPart"), "skinned draw is not a MeshPart");
        assert!(scene.proxies.iter().any(|p| p.id == d.id));
    }
    (scene.parts.len(), scene.skinned.len())
}

#[test]
fn every_drawn_part_is_a_dom_instance_in_edit_and_play() {
    let mut s = EditorSession::new();
    let (parts, skinned) = assert_every_draw_has_an_explorer_row(&s);
    assert!(parts > 0 && skinned == 0, "Edit draws the place only");
    s.play();
    for _ in 0..30 {
        s.tick(1. / 60.);
    }
    let (_, skinned) = assert_every_draw_has_an_explorer_row(&s);
    assert_eq!(
        skinned, 1,
        "Play draws exactly the one character, backed by its visual MeshPart"
    );
    s.stop();
    assert_eq!(assert_every_draw_has_an_explorer_row(&s).1, 0);
}

#[test]
fn character_is_revealed_when_play_starts() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let mut explorer = Explorer::default();
    s.play();
    for _ in 0..30 {
        s.tick(1. / 60.);
    }
    run(&mut explorer, &mut s, &ctx);
    let dm = s.dm.borrow();
    let model = character_model(&dm).unwrap();
    assert!(explorer.rows.rows().iter().any(|r| r.id == model));
}

#[test]
fn render_only_objects_are_the_documented_overlays() {
    let listed = &crate::config::explorer().render_only;
    assert!(listed.iter().all(|o| !o.is_empty()));
    assert!(
        listed.len() < 8,
        "new render-only objects must be justified in data/config/studio/explorer.toml"
    );
}

fn npc_first() -> EditorSession {
    let mut s = EditorSession::new();
    let ws = s.dm.borrow().find_service("Workspace").unwrap();
    let npc = s.insert_into("Model", ws).unwrap();
    s.insert_into("Humanoid", npc).unwrap();
    s.clear_selection();
    assert_eq!(character_model(&s.dm.borrow()), Some(npc));
    s
}

#[test]
fn audit_reveal_respawns() {
    use sentez_types::Variant;
    let mut s = npc_first();
    let mut explorer = Explorer::default();
    s.play();
    let mut seen = HashSet::new();
    for spawn in 0..3 {
        if spawn != 0 {
            s.play
                .as_ref()
                .unwrap()
                .runtime
                .run_source(
                    "game:GetService('Players').LocalPlayer:LoadCharacter()",
                    "respawn",
                    None,
                )
                .unwrap();
        }
        s.tick(1. / 60.);
        let dm = s.dm.borrow();
        let players = dm.find_service("Players").unwrap();
        let Some(Variant::Ref(Some(player))) = dm.property(players, "LocalPlayer") else {
            panic!()
        };
        let Some(Variant::Ref(Some(character))) = dm.property(player, "Character") else {
            panic!()
        };
        assert_ne!(character_model(&dm), Some(character));
        assert!(seen.insert(character));
        explorer.reveal_character(&s);
        assert_eq!(explorer.scroll_to.take(), Some(character));
        explorer.reveal_character(&s);
        assert_eq!(explorer.scroll_to, None);
        assert_every_draw_has_an_explorer_row(&s);
    }
    s.stop();
    explorer.reveal_character(&s);
    assert_eq!(explorer.revealed_character, None);
}

#[test]
fn audit_reveal_server() {
    let mut s = npc_first();
    let mut explorer = Explorer::default();
    s.start(sentez_luau::RunMode::Server);
    assert!(s.is_playing());
    explorer.reveal_character(&s);
    assert_eq!(explorer.scroll_to, None);
    assert_every_draw_has_an_explorer_row(&s);
    s.stop();
}

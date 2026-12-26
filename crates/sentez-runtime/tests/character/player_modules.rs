use super::*;

#[test]
pub(super) fn deleting_player_module_turns_controls_off_and_restore_brings_them_back() {
    let mut dm = baseplate();
    let player = player_scripts(&dm);
    let module = sentez_dom::starters::existing(&dm, player, "PlayerModule").unwrap();
    dm.destroy(module);
    let g = start(&dm);
    frames(&g, 10);
    assert!(all_lines(&g).is_empty(), "{:?}", all_lines(&g));
    lua(&g, "local h=game.Players.LocalPlayer.Character.Humanoid; print(h.Health>0 and workspace.CurrentCamera.CameraSubject~=h)");
    assert_eq!(last_line(&g), "true");
    assert!(
        walk_distance(&g) < 0.5,
        "controls must be off without PlayerModule"
    );
    sentez_dom::starters::restore(&mut dm, player).unwrap();
    let g = start(&dm);
    assert!(walk_distance(&g) > 1.);
}

#[test]
pub(super) fn broken_player_module_reports_and_does_not_crash() {
    let mut dm = baseplate();
    set_source(
        &mut dm,
        "PlayerModule",
        "local module = {}",
        "error('boom') local module = {}",
    );
    let g = start(&dm);
    frames(&g, 10);
    assert!(
        all_lines(&g)
            .iter()
            .any(|l| l.contains("PlayerModule") && l.contains("boom")),
        "{:?}",
        all_lines(&g)
    );
}

#[test]
pub(super) fn user_script_uses_player_module_parts() {
    let g = start(&baseplate());
    frames(&g, 10);
    for path in [
        "game:GetService('StarterPlayer').StarterPlayerScripts.PlayerModule",
        "game.Players.LocalPlayer.PlayerScripts.PlayerModule",
    ] {
        lua(&g, &format!("local pm=require({path}); local c=pm:GetControls(); c.Disable(); print(typeof(c.GetMoveVector()), pm:GetCameras() ~= nil); c.Enable()"));
        assert_eq!(last_line(&g), "Vector3 true", "{path}");
    }
}

#[test]
pub(super) fn editing_a_sub_module_changes_behaviour() {
    let g = start(&baseplate());
    assert!(walk_distance(&g) > 1.);
    let mut dm = baseplate();
    set_source(&mut dm, "ControlModule", "h:Move(v)", "h:Move(v*0)");
    assert!(walk_distance(&start(&dm)) < 0.5);
}

#[test]
pub(super) fn every_default_module_is_required_by_another_and_none_cycle() {
    use sentez_dom::starters;
    let entries = starters::entries(false);
    let mut graph = std::collections::BTreeMap::new();
    for (_, name, src) in &entries {
        let deps: Vec<&str> = entries
            .iter()
            .map(|(_, other, _)| *other)
            .filter(|other| src.contains(&format!("require(script.Parent.{other})")))
            .collect();
        graph.insert(*name, deps);
    }
    for (_, name, _) in &entries {
        let used = graph
            .iter()
            .any(|(owner, deps)| owner != name && deps.contains(name));
        assert!(
            used || ["PlayerModule", "PlayerScriptsLoader"].contains(name),
            "{name} is required by nobody"
        );
    }
    fn walk<'a>(
        g: &std::collections::BTreeMap<&'a str, Vec<&'a str>>,
        at: &'a str,
        path: &mut Vec<&'a str>,
    ) {
        assert!(!path.contains(&at), "cycle through {at}: {path:?}");
        path.push(at);
        for next in &g[at] {
            walk(g, next, path);
        }
        path.pop();
    }
    for name in graph.keys() {
        walk(&graph, name, &mut Vec::new());
    }
}

#[test]
pub(super) fn circular_require_is_an_error_not_a_hang() {
    let mut dm = baseplate();
    let player = player_scripts(&dm);
    for (name, other) in [("LoopA", "LoopB"), ("LoopB", "LoopA")] {
        let id = dm.create("ModuleScript").unwrap();
        dm.set_property(id, "Name", sentez_types::Variant::String(name.into()))
            .unwrap();
        dm.set_property(
            id,
            "Source",
            sentez_types::Variant::String(format!("return require(script.Parent.{other})")),
        )
        .unwrap();
        dm.set_parent(id, Some(player)).unwrap();
    }
    let g = start(&dm);
    lua(&g, "print(select(2, pcall(require, game:GetService('StarterPlayer').StarterPlayerScripts.LoopA)))");
    assert!(
        last_line(&g).contains("Requested module was required recursively"),
        "{:?}",
        all_lines(&g)
    );
}

#[test]
pub(super) fn default_skeleton_survives_missing_client_scripts() {
    use sentez_dom::{character::RIG, starters};
    for (character, script) in [(true, "Animate"), (false, "PlayerModule")] {
        let mut dm = baseplate();
        let parent = starters::container(&dm, character).unwrap();
        dm.destroy(starters::existing(&dm, parent, script).unwrap());
        let g = start(&dm);
        frames(&g, 10);
        lua(
            &g,
            r#"
local c=game.Players.LocalPlayer.Character
local bones,parts=0,0
for _,item in c:GetDescendants() do
    if item:IsA('Bone') then bones+=1 end
    if item:IsA('BasePart') then parts+=1 end
end
print(c.Humanoid.Animator.ClassName,c.Mannequin.root.pelvis.ClassName,bones,parts,c:FindFirstChild('Animate')~=nil)
"#,
        );
        assert_eq!(
            last_line(&g),
            format!("Animator Bone {} 2 {}", RIG.bone.len(), !character),
            "{:?}",
            all_lines(&g)
        );
    }
}

#[test]
pub(super) fn removing_controls_preserves_spawn_humanoid_and_camera_until_restore() {
    let mut dm = baseplate();
    shoulder(&mut dm);
    let scripts = player_scripts(&dm);
    let id = sentez_dom::starters::existing(&dm, scripts, "ControlModule").unwrap();
    dm.destroy(id);
    let g = start(&dm);
    assert!(walk_distance(&g) < 0.1);
    lua(&g,"local h=game.Players.LocalPlayer.Character.Humanoid; assert(h.Health>0 and workspace.CurrentCamera.CameraSubject==h); h:Move(Vector3.new(1,0,0)); assert(h.MoveDirection.X>0.99)");
    assert_eq!(
        g.runtime.cursor().unwrap(),
        (false, "LockCenter".to_owned())
    );
    sentez_dom::starters::restore(&mut dm, scripts).unwrap();
    assert!(walk_distance(&start(&dm)) > 1.);
}

#[test]
pub(super) fn player_modules_receive_no_private_arguments() {
    let mut dm = baseplate();
    let parent = player_scripts(&dm);
    let id = dm.create("ModuleScript").unwrap();
    dm.set_property(
        id,
        "Source",
        sentez_types::Variant::String("return select('#', ...)".into()),
    )
    .unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
    let g = start(&dm);
    lua(&g, "print(require(game.StarterPlayer.StarterPlayerScripts.ModuleScript), require(game.Players.LocalPlayer.PlayerScripts.ModuleScript))");
    assert_eq!(last_line(&g), "0 0");
}

#[test]
pub(super) fn outdated_saved_defaults_run_as_saved_and_say_how_to_restore() {
    let mut dm = baseplate();
    let parent = player_scripts(&dm);
    let id = sentez_dom::starters::existing(&dm, parent, "Config").unwrap();
    let old = r#"--[[ Config: every tunable of the default player scripts. Fed from data/config/player.toml and
data/characters/primitive/rig.toml by the engine; edit the data files, not this module. ]]
local engine = ...
return engine.config
"#;
    let saved = old.replace('\n', "\r\n");
    dm.set_property(id, "Source", sentez_types::Variant::String(saved.clone()))
        .unwrap();
    let g = start(&dm);
    assert!(
        lines(&g)
            .iter()
            .any(|l| l.contains("Restore Default Player Scripts")),
        "{:?}",
        lines(&g)
    );
    assert_eq!(
        dm.property(id, "Source").unwrap().as_str(),
        Some(saved.as_str())
    );
    let edited = old.replacen("every", "other", 1);
    assert!(!sentez_dom::starters::outdated_default(&dm, id, &edited));
}

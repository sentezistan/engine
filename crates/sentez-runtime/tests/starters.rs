use sentez_dom::{starters, DataModel};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_project::{place, templates};
use sentez_runtime::Game;
use sentez_types::Variant;
use std::{cell::RefCell, rc::Rc};

fn template(name: &str) -> DataModel {
    let t = templates::builtin()
        .into_iter()
        .find(|t| t.name == name)
        .unwrap();
    templates::instantiate(sentez_reflection::embedded(), &t).unwrap()
}
fn set_source(dm: &mut DataModel, id: sentez_types::InstanceId, src: &str) {
    dm.set_property(id, "Source", Variant::String(src.into()))
        .unwrap();
}
fn game(dm: &DataModel) -> Game {
    Game::from_json(&place::to_json(dm).unwrap()).unwrap()
}
fn texts(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().map(|l| l.text).collect()
}

#[test]
fn empty_project_stays_empty_after_save_and_play() {
    let g = game(&template("Empty"));
    g.start();
    g.tick(0.05);
    let dm = g.dm.borrow();
    assert_eq!(humanoids(&dm), 0);
    for character in [false, true] {
        if let Some(id) = starters::container(&dm, character) {
            assert!(dm.children(id).is_empty());
        }
    }
    drop(dm);
    let probe = "print(game.Players.LocalPlayer.Character == nil)";
    g.runtime.run_source(probe, "probe", None).unwrap();
    assert_eq!(texts(&g).last().map(String::as_str), Some("true"));
}

#[test]
fn player_content_starts_once_with_or_without_an_avatar() {
    for (name, manual) in [("Empty", false), ("Baseplate", false), ("Baseplate", true)] {
        let g = game(&template(name));
        if manual {
            let disable = "game.Players.CharacterAutoLoads = false";
            g.runtime.run_source(disable, "manual", None).unwrap();
        }
        let setup = r#"
            local gui = Instance.new("ScreenGui")
            gui.Name = "Menu"
            gui.ResetOnSpawn = false
            local script = Instance.new("LocalScript")
            script.Source = "print('menu started')"
            script.Parent = gui
            gui.Parent = game:GetService("StarterGui")
            local item = Instance.new("Folder")
            item.Name = "Inventory"
            item.Parent = game:GetService("StarterPack")
            game.Players.PlayerAdded:Connect(function(player)
                local folder = Instance.new("Folder")
                folder.Name = "Joined"
                folder.Parent = player.Backpack
            end)
        "#;
        g.runtime.run_source(setup, "setup", None).unwrap();
        g.start();
        g.tick(0.05);
        let verify = r#"
            local p = game.Players.LocalPlayer
            assert(p.PlayerGui.Menu)
            assert(p.Backpack.Joined and p.Backpack.Inventory)
            assert(#p.PlayerGui:GetChildren() == 1)
            assert(#p.Backpack:GetChildren() == 2)
        "#;
        g.runtime.run_source(verify, "verify", None).unwrap();
        if name == "Baseplate" {
            let reload = r#"
                local p = game.Players.LocalPlayer
                local menu = p.PlayerGui.Menu
                p:LoadCharacter()
                assert(p.Character and p.PlayerGui.Menu == menu)
                assert(#p.PlayerGui:GetChildren() == 1)
                assert(#p.Backpack:GetChildren() == 1)
                assert(p.Backpack.Inventory)
            "#;
            g.runtime.run_source(reload, "reload", None).unwrap();
            g.tick(0.05);
        }
        let starts = texts(&g).into_iter().filter(|s| s == "menu started").count();
        assert_eq!(starts, 1, "{name}");
    }
}

#[test]
fn gameplay_templates_hold_visible_editable_starter_scripts() {
    for name in ["Baseplate", "Classic Baseplate", "Flat Terrain"] {
        let dm = template(name);
        let player = starters::container(&dm, false).unwrap();
        let character = starters::container(&dm, true).unwrap();
        for (class, script, src) in starters::entries(false) {
            let id = starters::existing(&dm, player, script).unwrap();
            assert_eq!(dm.class(id), Some(class), "{name}/{script}");
            assert_eq!(dm.property(id, "Source").unwrap().as_str(), Some(src));
        }
        let animate = starters::existing(&dm, character, "Animate").unwrap();
        assert_eq!(dm.class(animate), Some("LocalScript"));
        assert!(starters::missing(&dm, player).is_empty());
        assert!(starters::missing(&dm, character).is_empty());
    }
}

fn headless(
    dm: DataModel,
    mode: sentez_luau::RunMode,
) -> (LuauRuntime, Rc<RefCell<DataModel>>, OutputLog) {
    let dm = Rc::new(RefCell::new(dm));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm.clone(), log.clone(), mode).unwrap();
    (rt, dm, log)
}
fn humanoids(dm: &DataModel) -> usize {
    let ws = dm.find_service("Workspace").unwrap();
    dm.descendants(ws)
        .iter()
        .filter(|&&i| dm.class(i) == Some("Humanoid"))
        .count()
}

#[test]
fn edit_mode_has_no_character_and_runs_nothing() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let module = starters::existing(&dm, player, "PlayerModule").unwrap();
    set_source(&mut dm, module, "print('edit ran');return {}");
    let character = starters::container(&dm, true).unwrap();
    let animate = starters::existing(&dm, character, "Animate").unwrap();
    set_source(&mut dm, animate, "print('animate edit ran')");
    let (rt, dm, log) = headless(dm, RunMode::Edit);
    rt.step(0.1);
    assert!(log.lines().is_empty());
    let d = dm.borrow();
    assert_eq!(humanoids(&d), 0);
    assert!(d.children(d.find_service("Players").unwrap()).is_empty());
}

#[test]
fn run_mode_is_server_only() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let module = starters::existing(&dm, player, "PlayerModule").unwrap();
    set_source(&mut dm, module, "print('client ran');return {}");
    let (rt, dm, log) = headless(dm, RunMode::Server);
    rt.run_scripts();
    rt.step(0.1);
    assert!(log.lines().iter().all(|l| l.text != "client ran"));
    assert_eq!(humanoids(&dm.borrow()), 0);
    let players = dm.borrow().find_service("Players").unwrap();
    assert!(dm.borrow().children(players).is_empty());
}

#[test]
fn edited_scripts_roundtrip_and_play_uses_them() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let character = starters::container(&dm, true).unwrap();
    let module = starters::existing(&dm, player, "PlayerModule").unwrap();
    set_source(&mut dm, module, "print('my controls');return {}");
    let animate = starters::existing(&dm, character, "Animate").unwrap();
    set_source(&mut dm, animate, "print('my animate')");
    let json = place::to_json(&dm).unwrap();
    let (back, _) = place::from_json(sentez_reflection::embedded(), &json).unwrap();
    let bp = starters::container(&back, false).unwrap();
    let id = starters::existing(&back, bp, "PlayerModule").unwrap();
    assert_eq!(
        back.property(id, "Source").unwrap().as_str(),
        Some("print('my controls');return {}")
    );
    let g = Game::from_json(&json).unwrap();
    g.start();
    g.tick(0.05);
    let out = texts(&g);
    assert!(out.contains(&"my controls".to_string()), "{out:?}");
    assert!(out.contains(&"my animate".to_string()), "{out:?}");
    assert!(!out.iter().any(|l| l.contains("Default scripts missing")));
}

#[test]
fn legacy_place_without_starters_still_plays() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let character = starters::container(&dm, true).unwrap();
    for id in [player, character] {
        for child in dm.children(id).to_vec() {
            dm.destroy(child);
        }
    }
    let g = game(&dm);
    g.start();
    g.tick(0.05);
    let ok = g
        .runtime
        .run_source(
            "print(game.Players.LocalPlayer.Character.Humanoid.Health)",
            "probe",
            None,
        )
        .is_ok();
    assert!(ok);
    assert_eq!(texts(&g).last().map(String::as_str), Some("100"));
}

#[test]
fn delete_then_restore_defaults() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let module = starters::existing(&dm, player, "PlayerModule").unwrap();
    let controls = starters::existing(&dm, player, "ControlModule").unwrap();
    dm.destroy(module);
    set_source(&mut dm, controls, "return 'edited'");
    assert_eq!(starters::missing(&dm, player), ["PlayerModule"]);
    starters::insert(&mut dm, player).unwrap();
    let controls = starters::existing(&dm, player, "ControlModule").unwrap();
    assert_eq!(
        dm.property(controls, "Source").unwrap().as_str(),
        Some("return 'edited'")
    );
    assert!(starters::missing(&dm, player).is_empty());
    starters::restore(&mut dm, player).unwrap();
    let original = starters::entries(false)
        .into_iter()
        .find(|e| e.1 == "ControlModule")
        .unwrap()
        .2;
    assert_eq!(
        dm.property(controls, "Source").unwrap().as_str(),
        Some(original)
    );
}

#[test]
fn restore_keeps_engine_services_native() {
    let mut dm = template("Baseplate");
    let parent = starters::container(&dm, false).unwrap();
    for name in ["ControlModule", "PlayerModule"] {
        dm.destroy(starters::existing(&dm, parent, name).unwrap());
    }
    let character = starters::container(&dm, true).unwrap();
    dm.destroy(starters::existing(&dm, character, "Animate").unwrap());
    starters::restore(&mut dm, parent).unwrap();
    assert!(starters::existing(&dm, character, "Animate").is_none());
    starters::restore(&mut dm, character).unwrap();
    assert!(starters::existing(&dm, character, "Animate").is_some());
    for name in ["Humanoid", "Movement", "Players", "Avatar", "Input"] {
        assert!(starters::existing(&dm, parent, name).is_none());
    }
    assert!(starters::missing(&dm, parent).is_empty());
}

fn added_names(added: &[starters::Added], dm: &DataModel) -> Vec<String> {
    added
        .iter()
        .map(|a| {
            assert_eq!(dm.name(a.id), a.name);
            assert!(dm.is_in_game(a.id));
            a.name.to_owned()
        })
        .collect()
}

#[test]
fn the_defaults_report_lists_exactly_the_scripts_that_were_created() {
    let all = starters::entries(false).len() + starters::entries(true).len();
    let mut full = template("Baseplate");
    assert!(starters::ensure(&mut full).unwrap().is_empty());

    let mut partial = template("Baseplate");
    let player = starters::container(&partial, false).unwrap();
    partial.destroy(starters::existing(&partial, player, "PlayerModule").unwrap());
    assert!(starters::ensure(&mut partial).unwrap().is_empty());
    assert_eq!(starters::missing(&partial, player), ["PlayerModule"]);

    let mut empty = template("Baseplate");
    let player = starters::container(&empty, false).unwrap();
    for id in empty.children(player).to_vec() {
        empty.destroy(id);
    }
    let added = starters::ensure(&mut empty).unwrap();
    assert!(added.is_empty());
    assert!(empty.children(player).is_empty());

    let mut bare = DataModel::new(sentez_reflection::embedded());
    let added = starters::ensure(&mut bare).unwrap();
    assert_eq!(added.len(), all);
    assert!(added.iter().any(|a| a.name == "Animate"));
    assert_eq!(added_names(&added, &bare).len(), all);
}

#[test]
fn output_says_added_for_created_scripts_and_not_replaced_for_deleted_ones() {
    let mut partial = template("Baseplate");
    let player = starters::container(&partial, false).unwrap();
    partial.destroy(starters::existing(&partial, player, "PlayerModule").unwrap());
    let (rt, _, _) = headless(partial, RunMode::Play);
    let lines = rt.defaults_lines(&["PlayerModule"]);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].1.contains("not replaced") && lines[0].1.contains("PlayerModule"));
    assert!(!lines[0].1.contains("built-in"));

    let mut empty = template("Baseplate");
    let player = starters::container(&empty, false).unwrap();
    for id in empty.children(player).to_vec() {
        empty.destroy(id);
    }
    let (rt, dm, _) = headless(empty, RunMode::Play);
    let lines = rt.defaults_lines(&["PlayerModule", "ControlModule"]);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].1.contains("not replaced") && lines[0].1.contains("PlayerModule"));
    let dm = dm.borrow();
    let player = starters::container(&dm, false).unwrap();
    assert!(starters::existing(&dm, player, "PlayerModule").is_none());

    let (rt, _, _) = headless(template("Baseplate"), RunMode::Play);
    assert!(rt.defaults_lines(&[]).is_empty());
}

#[test]
fn clearing_starters_survives_save_and_repeated_play() {
    for remove_model in [false, true] {
        let mut dm = template("Baseplate");
        let sp = dm.find_service("StarterPlayer").unwrap();
        if remove_model {
            dm.destroy(dm.find_first_child(sp, "StarterCharacter", false).unwrap());
        }
        for character in [false, true] {
            let folder = starters::container(&dm, character).unwrap();
            for id in dm.children(folder).to_vec() {
                dm.destroy(id);
            }
        }
        for _ in 0..2 {
            let g = game(&dm);
            g.start();
            g.tick(0.05);
            g.runtime.run_source(r#"
local p=game.Players.LocalPlayer
print(p.Character==nil,#p.PlayerScripts:GetChildren(),#game.StarterPlayer.StarterCharacterScripts:GetChildren())
p:LoadCharacter()
print(p.Character==nil)
"#,"probe",None).unwrap();
            assert_eq!(
                texts(&g),
                if remove_model {
                    ["true 0 0", "true"]
                } else {
                    ["false 0 0", "false"]
                }
            );
        }
    }
}

#[test]
fn missing_character_allows_a_custom_player_script() {
    let mut dm = template("Baseplate");
    let sp = dm.find_service("StarterPlayer").unwrap();
    dm.destroy(dm.find_first_child(sp, "StarterCharacter", false).unwrap());
    let folder = starters::container(&dm, false).unwrap();
    for id in dm.children(folder).to_vec() {
        dm.destroy(id);
    }
    let script = dm.create("LocalScript").unwrap();
    set_source(&mut dm,script,"local p=game.Players.LocalPlayer; print(p.Character==nil); p.Character=Instance.new('Model',workspace)");
    dm.set_parent(script, Some(folder)).unwrap();
    let g = game(&dm);
    g.start();
    g.runtime
        .run_source(
            "print(game.Players.LocalPlayer.Character.ClassName)",
            "probe",
            None,
        )
        .unwrap();
    assert_eq!(texts(&g), ["true", "Model"]);
}

#[test]
fn empty_module_sources_do_not_start_default_behaviour() {
    let mut dm = template("Baseplate");
    let folder = starters::container(&dm, false).unwrap();
    for id in dm.children(folder).to_vec() {
        set_source(&mut dm, id, "");
    }
    let g = game(&dm);
    g.start();
    g.tick(0.05);
    assert!(texts(&g).is_empty(), "{:?}", texts(&g));
}

#[test]
fn player_module_runs_once_from_the_live_copy_without_private_callbacks() {
    let mut dm = template("Baseplate");
    let parent = starters::container(&dm, false).unwrap();
    let id = starters::existing(&dm, parent, "PlayerModule").unwrap();
    set_source(
        &mut dm,
        id,
        r#"
print(script.Parent.ClassName,game.Players.LocalPlayer~=nil)
return {install=function() print("unexpected install") end}
"#,
    );
    let g = game(&dm);
    assert!(texts(&g).is_empty(), "{:?}", texts(&g));
    g.start();
    g.runtime.run_source("local p=game.Players.LocalPlayer; require(p.PlayerScripts.PlayerModule);p:LoadCharacter()","probe",None).unwrap();
    assert_eq!(texts(&g), ["PlayerScripts true"]);
}

#[test]
fn deleting_the_loader_keeps_modules_inert_and_viewport_usable() {
    let mut dm = template("Baseplate");
    let parent = starters::container(&dm, false).unwrap();
    let loader = starters::existing(&dm, parent, "PlayerScriptsLoader").expect("visible loader");
    dm.destroy(loader);
    let id = starters::existing(&dm, parent, "PlayerModule").unwrap();
    set_source(&mut dm, id, "print('unexpected start');return {}");
    let g = game(&dm);
    g.start();
    g.runtime.viewport(800., 600., 0., 0., 0.).unwrap();
    assert!(texts(&g).is_empty(), "{:?}", texts(&g));
}

#[test]
fn unrelated_config_is_not_loaded_or_modified_by_the_host() {
    let mut dm = template("Baseplate");
    let parent = starters::container(&dm, false).unwrap();
    for id in dm.children(parent).to_vec() {
        dm.destroy(id);
    }
    let chars = starters::container(&dm, true).unwrap();
    for id in dm.children(chars).to_vec() {
        dm.destroy(id);
    }
    let id = dm.create("ModuleScript").unwrap();
    dm.set_property(id, "Name", Variant::String("Config".into()))
        .unwrap();
    set_source(&mut dm, id, "print(script.Parent.ClassName);return {}");
    dm.set_parent(id, Some(parent)).unwrap();
    let g = game(&dm);
    g.start();
    g.runtime.run_source("local cfg=require(game.Players.LocalPlayer.PlayerScripts.Config); print(next(cfg)==nil)","probe",None).unwrap();
    assert_eq!(texts(&g), ["PlayerScripts", "true"]);
}

#[test]
fn viewport_and_focus_events_work_without_camera_scripts() {
    let mut dm = template("Baseplate");
    let parent = starters::container(&dm, false).unwrap();
    for id in dm.children(parent).to_vec() {
        dm.destroy(id);
    }
    let g = game(&dm);
    g.start();
    g.runtime.run_source(r#"
local input=game:GetService('UserInputService')
input.WindowFocusReleased:Connect(function() print('blur') end)
input.InputChanged:Connect(function(i) if i.UserInputType==Enum.UserInputType.MouseWheel then print('wheel',i.Position.Z) end end)
"#,"probe",None).unwrap();
    g.runtime.viewport(800., 600., 3., -4., 1.).unwrap();
    let probe="local d=game:GetService('UserInputService'):GetMouseDelta();print(d.X,d.Y,workspace.CurrentCamera.ViewportSize.X)";
    g.runtime.run_source(probe, "probe", None).unwrap();
    g.tick(0.05);
    g.runtime.run_source(probe, "probe", None).unwrap();
    g.runtime.input("Blur", "", "End", 0., 0., 0.).unwrap();
    assert_eq!(texts(&g), ["wheel 1", "3 -4 800", "0 0 800", "blur"]);
}

#[test]
fn restoring_player_scripts_preserves_custom_animate() {
    let mut dm = template("Baseplate");
    let player = starters::container(&dm, false).unwrap();
    let character = starters::container(&dm, true).unwrap();
    let animate = starters::existing(&dm, character, "Animate").unwrap();
    set_source(&mut dm, animate, "print('custom animation')");
    starters::restore(&mut dm, player).unwrap();
    assert!(dm.property(animate, "Source").unwrap().as_str() == Some("print('custom animation')"));
}

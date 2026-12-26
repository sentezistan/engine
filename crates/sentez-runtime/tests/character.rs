use sentez_project::{place, templates};
use sentez_runtime::Game;
fn key(g: &Game, k: &str, pressed: bool) {
    g.runtime
        .input(
            "Keyboard",
            k,
            if pressed { "Begin" } else { "End" },
            0.,
            0.,
            0.,
        )
        .unwrap();
}
fn frames(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}
fn lua(g: &Game, src: &str) {
    g.runtime.run_source(src, "probe", None).unwrap();
}
fn lines(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().take(6).map(|l| l.text).collect()
}
#[test]
fn baseplate_play() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=Vector3.new(20,30,1);b.Position=Vector3.new(0,8,-11)
print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Y)
"#,
    );
    key(&g, "W", true);
    frames(&g, 6);
    key(&g, "Space", true);
    frames(&g, 12);
    key(&g, "Space", false);
    lua(&g,"print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Y>8,workspace.CurrentCamera.Focus.Position.Z < -2)");
    frames(&g, 60);
    lua(&g,"local z=game.Players.LocalPlayer.Character.PrimaryPart.Position.Z;print(z < -9 and z > -11)");
    assert_eq!(lines(&g), ["4", "true true", "true"]);
}
#[test]
fn obby_checkpoint_and_kill() {
    let g = Game::from_json(include_str!("../../../examples/obby/game.snplace")).unwrap();
    assert!(g.warnings.is_empty(), "{:?}", g.warnings);
    g.start();
    lua(&g,"local p=game.Players.LocalPlayer;p.Character.Humanoid.Died:Connect(function() print('died') end);p.CharacterAdded:Connect(function(c) print('checkpoint',c.PrimaryPart.Position.Z) end)");
    key(&g, "W", true);
    frames(&g, 85);
    key(&g, "W", false);
    frames(&g, 40);
    assert_eq!(lines(&g), ["died", "checkpoint -17"]);
}
#[test]
fn tilted_pad_respawns_upright() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local pad=Instance.new('SpawnLocation',workspace)
pad.Anchored=true
pad.Size=Vector3.new(12,2,12)
pad.CFrame=CFrame.new(28,8,12)*CFrame.Angles(0,0,0.2)
local p=game.Players.LocalPlayer
p.RespawnLocation=pad
p:LoadCharacter()
local root=p.Character.PrimaryPart
assert(root.CFrame.UpVector.Y>0.999)
assert(math.abs(root.Position.Y-(pad.Position.Y+pad.CFrame.UpVector.Y+root.Size.Y/2+p.Character.Humanoid.HipHeight))<0.001)
print('upright')
"#,
    );
    assert!(
        lines(&g).iter().any(|l| l.contains("upright")),
        "{:?}",
        lines(&g)
    );
}

#[test]
fn rigid_character_after_ten_thousand_frames() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
local wall=Instance.new('Part',workspace)
wall.Anchored=true;wall.Size=Vector3.new(40,30,1);wall.Position=Vector3.new(0,8,-6)
local c=game.Players.LocalPlayer.Character
local root=c.PrimaryPart
local initial={}
for _,p in c:GetDescendants() do
 if p:IsA('BasePart') then initial[p]={p.Size,root.CFrame:PointToObjectSpace(p.Position)} end
end
local start=root.Position
local moved,turned,jumped=false,false,false
_G.checkMotion=function() assert(moved and turned and jumped,'expected actual movement') end
_G.checkRigid=function()
 assert(game.Players.LocalPlayer.Character==c and c.Parent==workspace,'unexpected character replacement')
 moved=moved or (root.Position-start).Magnitude>1
 turned=turned or math.abs(root.CFrame.LookVector.X)>.5
 jumped=jumped or root.Position.Y>start.Y+1
 for p,v in initial do
  local f=p.CFrame
  assert(p.Size==v[1],p.Name)
  assert(math.abs(f.RightVector:Dot(f.UpVector))<.0001 and math.abs(f.LookVector:Dot(f.RightVector))<.0001 and math.abs(f.UpVector:Dot(f.LookVector))<.0001,p.Name)
  for _,axis in {f.RightVector,f.UpVector,f.LookVector} do
   assert(math.abs(axis.Magnitude-1)<.0001,p.Name..' axis '..axis.Magnitude)
  end
  assert((root.CFrame:PointToObjectSpace(p.Position)-v[2]).Magnitude<.005,p.Name..' offset')
 end
end
"#,
    );
    let keys = ["W", "D", "A", "S"];
    for i in 0..10000 {
        if i % 32 == 0 {
            key(&g, keys[(i / 32 + 3) % 4], false);
            key(&g, keys[i / 32 % 4], true);
        }
        if i % 100 == 60 || i % 100 == 61 {
            key(&g, "Space", i % 100 == 60);
        }
        g.tick(match i % 400 {
            0 => 1e-7,
            100 => 0.3,
            _ => 1. / 60.,
        });
        lua(&g, "_G.checkRigid()");
        assert!(lines(&g).is_empty(), "frame {i}: {:?}", lines(&g));
    }
    lua(&g, "_G.checkMotion()");
    assert!(lines(&g).is_empty(), "{:?}", lines(&g));
}
fn last_line(g: &Game) -> String {
    g.log.lines().last().unwrap().text.trim().to_owned()
}

fn all_lines(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().map(|l| l.text).collect()
}

fn baseplate() -> sentez_dom::DataModel {
    templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap()
}

/// Opts a place into the over-the-shoulder camera preset (the default is Roblox's orbit).
fn shoulder(dm: &mut sentez_dom::DataModel) {
    let players = dm.find_service("StarterPlayer").unwrap();
    let preset = sentez_types::Variant::String("tps_shoulder".into());
    dm.set_attribute(players, "CameraPreset", Some(preset));
}

fn player_scripts(dm: &sentez_dom::DataModel) -> sentez_types::InstanceId {
    sentez_dom::starters::container(dm, false).unwrap()
}

fn set_source(dm: &mut sentez_dom::DataModel, name: &str, from: &str, to: &str) {
    let id = sentez_dom::starters::existing(dm, player_scripts(dm), name).unwrap();
    let src = dm
        .property(id, "Source")
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned();
    assert!(src.contains(from), "{name} lacks {from}");
    dm.set_property(
        id,
        "Source",
        sentez_types::Variant::String(src.replace(from, to)),
    )
    .unwrap();
}

fn start(dm: &sentez_dom::DataModel) -> Game {
    let g = Game::from_json(&place::to_json(dm).unwrap()).unwrap();
    g.start();
    g
}

fn walk_distance(g: &Game) -> f64 {
    let z = |g: &Game| {
        lua(
            g,
            "print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Z)",
        );
        last_line(g).parse::<f64>().unwrap()
    };
    frames(g, 20);
    let before = z(g);
    key(g, "W", true);
    frames(g, 30);
    (z(g) - before).abs()
}

#[test]
fn deleting_player_module_turns_controls_off_and_restore_brings_them_back() {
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
fn broken_player_module_reports_and_does_not_crash() {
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
fn user_script_uses_player_module_parts() {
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
fn editing_a_sub_module_changes_behaviour() {
    let g = start(&baseplate());
    assert!(walk_distance(&g) > 1.);
    let mut dm = baseplate();
    set_source(&mut dm, "ControlModule", "h:Move(v)", "h:Move(v*0)");
    assert!(walk_distance(&start(&dm)) < 0.5);
}

#[test]
fn every_default_module_is_required_by_another_and_none_cycle() {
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
fn circular_require_is_an_error_not_a_hang() {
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
fn default_skeleton_survives_missing_client_scripts() {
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
fn removing_controls_preserves_spawn_humanoid_and_camera_until_restore() {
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
fn native_humanoid_damage_and_terminal_state() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local c=game.Players.LocalPlayer.Character
local h=c.Humanoid
local shield=c:FindFirstChildOfClass('ForceField') or Instance.new('ForceField',c)
local log={}
h.HealthChanged:Connect(function(hp) table.insert(log,tostring(hp)) end)
h.StateChanged:Connect(function(_,s) table.insert(log,s.Name) end)
h.Died:Connect(function() table.insert(log,'Died') end)
h:TakeDamage(30)
assert(h.Health==h.MaxHealth)
shield:Destroy()
h:ChangeState(Enum.HumanoidStateType.Seated)
h:TakeDamage(25)
h:TakeDamage(500)
h:TakeDamage(10)
h:ChangeState(Enum.HumanoidStateType.Running)
print(table.concat(log,','),h:GetState().Name)
"#,
    );
    assert_eq!(last_line(&g), "Seated,75,0,Dead,Died Dead");
}

#[test]
fn standalone_health_clamps_and_fires_without_a_player() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local h=Instance.new('Humanoid')
h.HealthChanged:Connect(function(v) print('hp',v) end)
h.MaxHealth=30
assert(h.Health==30)
h.Health=0
h.Health=10
print(h.Health,h:GetState().Name)
h:Destroy()
"#,
    );
    assert!(all_lines(&g).iter().any(|v| v == "hp 30"));
    assert_eq!(last_line(&g), "0 Dead");
}

#[test]
fn manual_reload_cancels_old_death_timer() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
 local ps=game.Players
 local p=ps.LocalPlayer
 ps.RespawnTime=0.05
 local old=p.Character
 local events={}
 p.CharacterRemoving:Connect(function(c) assert(c==old);table.insert(events,'remove') end)
 p.CharacterAdded:Connect(function(c) assert(ps:GetPlayerFromCharacter(c)==p);table.insert(events,'add') end)
 old.Humanoid.Health=0
 p:LoadCharacterAsync()
 p.Character:SetAttribute('Manual',true)
 print(table.concat(events,','))
 "#,
    );
    assert_eq!(last_line(&g), "remove,add");
    frames(&g, 12);
    lua(
        &g,
        "print(game.Players.LocalPlayer.Character:GetAttribute('Manual'))",
    );
    assert_eq!(last_line(&g), "true");
}

#[test]
fn newest_action_can_unbind_itself_and_blur_clears_keys() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
 local cas=game:GetService('ContextActionService')
 local u=game:GetService('UserInputService')
 local key=Enum.KeyCode.W
 cas:BindAction('old',function(n,s) print(n,s.Name) return Enum.ContextActionResult.Sink end,false,key)
 cas:BindAction('new',function(n,s) print(n,s.Name);cas:UnbindAction(n);return Enum.ContextActionResult.Pass end,false,key)
 u.InputEnded:Connect(function(_,used) print(used,u:IsKeyDown(key),#u:GetKeysPressed()) end)
 "#,
    );
    key(&g, "W", true);
    g.runtime.input("Blur", "", "End", 0., 0., 0.).unwrap();
    assert!(all_lines(&g).ends_with(&[
        "new Begin".into(),
        "old Begin".into(),
        "old End".into(),
        "true false 0".into()
    ]));
}

fn break_config(dm: &mut sentez_dom::DataModel) {
    let player = player_scripts(dm);
    let config = sentez_dom::starters::existing(dm, player, "Config").unwrap();
    dm.set_property(
        config,
        "Source",
        sentez_types::Variant::String("error('cfgboom')".into()),
    )
    .unwrap();
}

fn animate_errors(g: &Game) -> Vec<String> {
    all_lines(g)
        .into_iter()
        .filter(|l| l.contains("Animate") && l.contains("cfgboom"))
        .collect()
}

#[test]
fn broken_animate_config_errors_once_with_context_and_deleted_animate_is_silent() {
    let mut dm = baseplate();
    break_config(&mut dm);
    let g = start(&dm);
    frames(&g, 10);
    let errors = animate_errors(&g);
    assert_eq!(errors.len(), 1, "{:?}", all_lines(&g));
    assert!(
        errors[0].contains("Animate")
            && errors[0].contains("Config")
            && errors[0].contains("cfgboom")
    );

    let character = sentez_dom::starters::container(&dm, true).unwrap();
    dm.destroy(sentez_dom::starters::existing(&dm, character, "Animate").unwrap());
    let g = start(&dm);
    frames(&g, 10);
    assert!(animate_errors(&g).is_empty(), "{:?}", all_lines(&g));
}

const APPEARANCE_PROBE: &str = r#"
local Players = game:GetService('Players')
_G.events = {}
local function note(s) table.insert(_G.events, s) end
Players.PlayerAdded:Connect(function(p)
    p.CharacterAdded:Connect(function() note('added:' .. tostring(p:HasAppearanceLoaded())) end)
    p.CharacterAppearanceLoaded:Connect(function() note('loaded:' .. tostring(p:HasAppearanceLoaded())) end)
end)
"#;

fn add_script(
    dm: &mut sentez_dom::DataModel,
    service: &str,
    class: &str,
    name: &str,
    source: &str,
) {
    use sentez_types::Variant;
    let parent = dm.get_service(service).unwrap();
    let id = dm.create(class).unwrap();
    dm.set_property(id, "Name", Variant::String(name.into()))
        .unwrap();
    dm.set_property(id, "Source", Variant::String(source.into()))
        .unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
}

fn events(g: &Game) -> String {
    lua(g, "print('E=' .. table.concat(_G.events, ','))");
    all_lines(g)
        .into_iter()
        .rev()
        .find_map(|l| l.strip_prefix("E=").map(str::to_owned))
        .unwrap()
}

#[test]
fn appearance_is_a_phase_after_the_character_exists_and_survives_respawn() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    let g = start(&dm);
    frames(&g, 5);
    assert_eq!(events(&g), "added:false,loaded:true");
    lua(&g, "assert(game.Players.LocalPlayer:HasAppearanceLoaded())");
    lua(&g, "game.Players.LocalPlayer:LoadCharacter()");
    assert_eq!(
        events(&g),
        "added:false,loaded:true,added:false,loaded:true"
    );
    lua(&g, "game.Players.LocalPlayer.Character.Humanoid.Health = 0");
    frames(&g, 900);
    assert_eq!(
        events(&g).split(',').count(),
        6,
        "death respawn adds one more cycle: {}",
        events(&g)
    );
    lua(&g, "assert(game.Players.LocalPlayer:HasAppearanceLoaded())");
}

#[test]
fn a_failure_between_character_and_appearance_is_not_reported_as_loaded() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    add_script(
        &mut dm,
        "StarterGui",
        "LocalScript",
        "Broken",
        "this is not luau",
    );
    let g = start(&dm);
    frames(&g, 5);
    assert_eq!(events(&g), "added:false");
    lua(
        &g,
        "local p = game.Players.LocalPlayer print('S=' .. tostring(p.Character ~= nil) .. tostring(p:HasAppearanceLoaded()))",
    );
    assert!(
        all_lines(&g).iter().any(|l| l == "S=truefalse"),
        "{:?}",
        all_lines(&g)
    );
}

#[test]
fn stop_discards_the_appearance_state_and_the_next_play_starts_clean() {
    let mut dm = baseplate();
    add_script(
        &mut dm,
        "ServerScriptService",
        "Script",
        "Probe",
        APPEARANCE_PROBE,
    );
    let json = place::to_json(&dm).unwrap();
    for _ in 0..2 {
        let g = Game::from_json(&json).unwrap();
        g.start();
        frames(&g, 5);
        assert_eq!(events(&g), "added:false,loaded:true");
        g.runtime.shutdown();
        lua(
            &g,
            "local n = 0 for _, d in workspace:GetDescendants() do if d:IsA('Humanoid') then n += 1 end end print('N=' .. tostring(game.Players.LocalPlayer) .. ',' .. n)",
        );
        assert!(
            all_lines(&g).iter().any(|l| l == "N=nil,0"),
            "{:?}",
            all_lines(&g)
        );
    }
}

#[test]
fn player_modules_receive_no_private_arguments() {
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
fn outdated_saved_defaults_run_as_saved_and_say_how_to_restore() {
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

#[test]
fn controls_enable_false_stops_input_and_can_rebind() {
    let g = start(&baseplate());
    key(&g, "W", true);
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
print(c:GetMoveVector().Magnitude > 0)
c:Enable(false)
print(c:GetMoveVector().Magnitude == 0, p.Character.Humanoid.MoveDirection.Magnitude == 0)
"#,
    );
    assert_eq!(lines(&g), ["true", "true true"]);
    key(&g, "W", false);
    key(&g, "D", true);
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
print(c:IsEnabled(), c:GetMoveVector().Magnitude == 0)
c:Enable()
"#,
    );
    assert_eq!(last_line(&g), "false true");
    key(&g, "D", false);
    key(&g, "W", true);
    frames(&g, 2);
    lua(&g, "local c=require(game.Players.LocalPlayer.PlayerScripts.PlayerModule):GetControls(); print(c:IsEnabled(), c:GetMoveVector().Z < 0)");
    assert_eq!(last_line(&g), "true true");
}

#[test]
fn controls_report_input_separately_from_world_direction() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local cam = workspace.CurrentCamera
cam.CameraType = Enum.CameraType.Scriptable
cam.CFrame = CFrame.lookAt(Vector3.new(), Vector3.new(1,0,0))
"#,
    );
    key(&g, "W", true);
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
print(c:GetMoveVector().Z < -0.99, p.Character.Humanoid.MoveDirection.X > 0.99)
"#,
    );
    assert_eq!(last_line(&g), "true true");
}

#[test]
fn controls_repeated_disable_preserves_scripted_motion() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
c:Disable()
local h = p.Character.Humanoid
h:Move(Vector3.new(1,0,0))
c:Disable()
print(h.MoveDirection.X > 0.99)
"#,
    );
    assert_eq!(last_line(&g), "true");
}

#[test]
fn shoulder_camera_accepts_root_without_primary_part() {
    let g = start(&baseplate());
    frames(&g, 2);
    let before = all_lines(&g);
    lua(&g, "local c=game.Players.LocalPlayer.Character; assert(c.Humanoid.RootPart); c.PrimaryPart=nil");
    frames(&g, 3);
    assert_eq!(all_lines(&g), before);
}

#[test]
fn shoulder_camera_releases_and_recovers_mouse_on_subject_change() {
    let mut dm = baseplate();
    shoulder(&mut dm);
    let g = start(&dm);
    frames(&g, 2);
    let probe = "print(game:GetService('UserInputService').MouseBehavior.Name)";
    lua(&g, probe);
    lua(&g, "workspace.CurrentCamera.CameraSubject=nil");
    frames(&g, 2);
    lua(&g, probe);
    lua(
        &g,
        "workspace.CurrentCamera.CameraSubject=game.Players.LocalPlayer.Character.Humanoid",
    );
    frames(&g, 2);
    lua(&g, probe);
    assert_eq!(lines(&g), ["LockCenter", "Default", "LockCenter"]);
}

#[test]
fn starter_character_is_editable_saved_and_cloned_on_every_spawn() {
    for t in templates::builtin() {
        let mut dm = templates::instantiate(sentez_reflection::embedded(), &t).unwrap();
        let sp = dm.find_service("StarterPlayer").unwrap();
        let model = dm
            .find_first_child(sp, "StarterCharacter", false)
            .expect("editable character template");
        assert!(dm.is_a(model, "Model"));
        let h = dm.find_first_child_of_class(model, "Humanoid").unwrap();
        dm.set_property(h, "WalkSpeed", sentez_types::Variant::Float(27.))
            .unwrap();
        let g = start(&dm);
        lua(
            &g,
            r#"
local source=game.StarterPlayer.StarterCharacter
local p=game.Players.LocalPlayer
local first=p.Character
assert(first~=source and first.Parent==workspace)
assert(first.PrimaryPart~=source.PrimaryPart and first.PrimaryPart.Parent==first)
assert(first.Humanoid.WalkSpeed==27)
first.Humanoid.WalkSpeed=10
assert(source.Humanoid.WalkSpeed==27)
source.Humanoid.WalkSpeed=31
p:LoadCharacter()
assert(p.Character~=first and p.Character.Humanoid.WalkSpeed==31)
assert(source.Parent==game.StarterPlayer)
print("cloned")
"#,
        );
        assert_eq!(last_line(&g), "cloned");
    }
}

#[test]
fn legacy_play_exposes_a_template_before_first_spawn() {
    let dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
    let g = start(&dm);
    lua(
        &g,
        "print(game.StarterPlayer:FindFirstChild('StarterCharacter')~=nil)",
    );
    assert_eq!(last_line(&g), "true");
}

#[test]
fn invalid_starter_character_preserves_current_player() {
    let g = start(&baseplate());
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local first=p.Character
local source=game.StarterPlayer.StarterCharacter
source.Humanoid.Archivable=false
local ok,why=pcall(function() p:LoadCharacter() end)
print(ok, string.find(tostring(why),"StarterCharacter")~=nil, p.Character==first, first.Parent==workspace)
"#,
    );
    assert_eq!(last_line(&g), "false true true true");
}

#[test]
fn persistent_gui_is_not_recloned_or_restarted_on_respawn() {
    let mut dm = baseplate();
    let starter = dm.get_service("StarterGui").unwrap();
    for (name, reset) in [("Overlay", false), ("Round", true)] {
        let gui = dm.create("ScreenGui").unwrap();
        dm.set_property(gui, "Name", sentez_types::Variant::String(name.into()))
            .unwrap();
        dm.set_property(gui, "ResetOnSpawn", sentez_types::Variant::Bool(reset))
            .unwrap();
        dm.set_parent(gui, Some(starter)).unwrap();
        let script = dm.create("LocalScript").unwrap();
        dm.set_property(
            script,
            "Source",
            sentez_types::Variant::String("print(script.Parent.Name)".into()),
        )
        .unwrap();
        dm.set_parent(script, Some(gui)).unwrap();
    }
    let g = start(&dm);
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local pg=p.PlayerGui
local old=pg.Overlay
local temp=pg.Round
local extra=Instance.new('ScreenGui',pg)
extra.ResetOnSpawn=false
extra.Name='User'
p:LoadCharacter()
print(pg.Overlay==old,pg.Round~=temp,pg:FindFirstChild('User')==extra,#pg:GetChildren())
p:LoadCharacter()
print(pg.Overlay==old,#pg:GetChildren())
"#,
    );
    let logs = all_lines(&g);
    assert!(logs.contains(&"true true true 3".to_owned()), "{logs:?}");
    assert_eq!(logs.last().unwrap(), "true 3");
    assert_eq!(logs.iter().filter(|s| s.as_str() == "Overlay").count(), 1);
    assert_eq!(logs.iter().filter(|s| s.as_str() == "Round").count(), 3);
}

#[test]
fn player_gui_exists_before_spawn_and_respects_service_reset_setting() {
    let mut dm = baseplate();
    let starter = dm.get_service("StarterGui").unwrap();
    dm.set_property(
        starter,
        "ResetPlayerGuiOnSpawn",
        sentez_types::Variant::Bool(false),
    )
    .unwrap();
    let parent = player_scripts(&dm);
    let id = dm.create("LocalScript").unwrap();
    dm.set_property(
        id,
        "Source",
        sentez_types::Variant::String(
            "local p=game.Players.LocalPlayer; Instance.new('Folder',p.PlayerGui).Name='Before'"
                .into(),
        ),
    )
    .unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
    let g = start(&dm);
    lua(
        &g,
        r#"
local p=game.Players.LocalPlayer
local before=p.PlayerGui:FindFirstChild('Before')
local hud=Instance.new('ScreenGui',p.PlayerGui)
p:LoadCharacter()
print(before~=nil,p.PlayerGui:FindFirstChild('Before')==before,p.PlayerGui:FindFirstChildOfClass('ScreenGui')==hud)
"#,
    );
    assert_eq!(last_line(&g), "true true true");
}

#[test]
fn tool_equip_switch_activation_and_unequip() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
        local p=game.Players.LocalPlayer
        local h=p.Character.Humanoid
        local a=Instance.new('Tool',p.Backpack)
        local b=Instance.new('Tool',p.Backpack)
        h:EquipTool(a)
        assert(a.Parent==p.Backpack)
        a.RequiresHandle=false
        b.RequiresHandle=false
        local events={}
        a.Equipped:Connect(function(m) assert(m==p:GetMouse()) table.insert(events,'equip') end)
        a.Activated:Connect(function() table.insert(events,'activate') end)
        a.Deactivated:Connect(function() table.insert(events,'stop') end)
        a.Unequipped:Connect(function() table.insert(events,'away') end)
        h:EquipTool(a)
        a.Enabled=false
        a:Activate()
        a.Enabled=true
        a:Activate()
        a:Deactivate()
        h:EquipTool(b)
        assert(a.Parent==p.Backpack and b.Parent==p.Character)
        h:UnequipTools()
        assert(b.Parent==p.Backpack)
        assert(table.concat(events,',')=='equip,activate,stop,away')
    "#,
    );
}

#[test]
fn falling_state_emits_enter_and_exit() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
        local h=game.Players.LocalPlayer.Character.Humanoid
        local states=Enum.HumanoidStateType
        local values={}
        h.FallingDown:Connect(function(on) table.insert(values,on) end)
        h:ChangeState(states.FallingDown)
        h:ChangeState(states.GettingUp)
        assert(#values==2 and values[1] and not values[2])
    "#,
    );
}

#[test]
fn pending_respawn_respects_a_departed_player() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        r#"
        local p=game.Players.LocalPlayer
        game.Players.RespawnTime=0.05
        _G.before=p.Character
        p.Character.Humanoid.Health=0
        p.Parent=nil
    "#,
    );
    frames(&g, 15);
    lua(&g, "assert(game.Players.LocalPlayer.Character==_G.before)");
}

#[test]
fn default_controls_respect_manual_tool_activation_and_focus_loss() {
    let g = Game::from_json(&place::to_json(&baseplate()).unwrap()).unwrap();
    g.start();
    frames(&g, 3);
    lua(
        &g,
        r#"
        local p=game.Players.LocalPlayer
        local t=Instance.new('Tool',p.Backpack)
        t.RequiresHandle=false
        p.Character.Humanoid:EquipTool(t)
        _G.events=''
        t.Activated:Connect(function() _G.events..='+' end)
        t.Deactivated:Connect(function() _G.events..='-' end)
    "#,
    );
    let click = |phase| {
        g.runtime
            .input("MouseButton1", "Unknown", phase, 0., 0., 0.)
            .unwrap()
    };
    click("Begin");
    g.runtime.input("Blur", "", "End", 0., 0., 0.).unwrap();
    click("End");
    lua(&g,"assert(_G.events=='+-',_G.events);game.Players.LocalPlayer.Character.Tool.ManualActivationOnly=true");
    click("Begin");
    click("End");
    lua(&g, "assert(_G.events=='+-',_G.events)");
}

#[test]
fn controlled_parts_keep_script_anchoring() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    frames(&g, 12);
    lua(
        &g,
        r#"
        local c=game.Players.LocalPlayer.Character
        assert(not c.PrimaryPart.Anchored)
        for _,v in ipairs(c:GetDescendants()) do
            if v:IsA("BasePart") then assert(not v.Anchored,v.Name) end
        end
        c.PrimaryPart.Anchored=true
        c:SetAttribute("Pinned",c.PrimaryPart.Position)
    "#,
    );
    key(&g, "W", true);
    frames(&g, 15);
    lua(
        &g,
        r#"
        local c=game.Players.LocalPlayer.Character
        assert(c.PrimaryPart.Anchored)
        assert(c.PrimaryPart.Position==c:GetAttribute("Pinned"))
    "#,
    );
}

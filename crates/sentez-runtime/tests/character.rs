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
    assert!(
        all_lines(&g)
            .iter()
            .any(|l| l.contains("PlayerModule is not in StarterPlayerScripts")),
        "{:?}",
        all_lines(&g)
    );
    lua(&g, "print(game.Players.LocalPlayer ~= nil)");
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
        "function module.install()",
        "function module.install() error('boom') end local function unused()",
    );
    let g = start(&dm);
    frames(&g, 10);
    assert!(
        all_lines(&g)
            .iter()
            .any(|l| l.contains("PlayerModule failed to load") && l.contains("boom")),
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
            used || ["PlayerModule", "Players"].contains(name),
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
print(c.Humanoid.Animator.ClassName,c.HumanoidRootPart.root.pelvis.ClassName,bones,parts,c:FindFirstChild('Animate')~=nil)
"#,
        );
        assert_eq!(
            last_line(&g),
            format!("Animator Bone {} 1 {}", RIG.bone.len(), !character),
            "{:?}",
            all_lines(&g)
        );
    }
}

#[test]
fn removing_controls_preserves_spawn_humanoid_and_camera_until_restore() {
    let mut dm = baseplate();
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

use super::*;

#[test]
fn floor_material_tracks_surface_changes_takeoff_and_landing() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local floor = Instance.new("Part", workspace)
floor.Name = "Platform"
floor.Anchored = true
floor.Size = Vector3.new(100, 2, 100)
floor.Position = Vector3.new(0, -1, 0)
floor.Material = Enum.Material.Wood
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(
        r#"
local h = game.Players.LocalPlayer.Character.Humanoid
local function frames(n)
    for _ = 1, n do task.wait() end
end
frames(45)
print(h.FloorMaterial.Name)
workspace.Platform.Material = Enum.Material.Concrete
frames(2)
print(h.FloorMaterial.Name)
h.Jump = true
frames(3)
print(h.FloorMaterial.Name)
frames(60)
print(h.FloorMaterial.Name)
"#,
        "test",
        None,
    )
    .unwrap();
    for _ in 0..120 {
        rt.step(1. / 60.);
    }
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["Wood", "Concrete", "Air", "Concrete"]);
}

#[test]
pub(super) fn player_lifecycle() {
    let (rt, log) = rt();
    rt.run_source(r#"
local ps = game:GetService('Players')
local s=Instance.new('SpawnLocation', workspace)
s.Position=Vector3.new(12,5,4)
ps.PlayerAdded:Connect(function(p)
print('added',ps.LocalPlayer==p,ps.RespawnTime)
p.CharacterAdded:Connect(function(c) print('spawn',c.PrimaryPart.Position.X,c:FindFirstChildOfClass('ForceField')~=nil) end)
p.CharacterRemoving:Connect(function() print('remove') end)
end)
ps.PlayerRemoving:Connect(function() print('left') end)
"#,"test",None).unwrap();
    rt.run_scripts();
    rt.run_source("game.Players.LocalPlayer:LoadCharacter()", "test", None)
        .unwrap();
    rt.shutdown();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        [
            "added true 5",
            "spawn 12 true",
            "remove",
            "spawn 12 true",
            "remove",
            "left"
        ]
    );
}

#[test]
pub(super) fn manual_spawn() {
    let (rt, log) = rt();
    rt.run_source(
        "game:GetService('Players').CharacterAutoLoads=false",
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source("local p=game.Players.LocalPlayer; print(p.Character);p:LoadCharacter();print(p.Character.PrimaryPart.Position.Y)","test",None).unwrap();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        ["nil", "10"]
    );
}

#[test]
pub(super) fn block_avatar_and_starter_copies() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    {
        let mut dm = dm.borrow_mut();
        let starter = dm.get_service("StarterPlayer").unwrap();
        let block = sentez_dom::block_character::build(&mut dm).unwrap();
        dm.set_parent(block, Some(starter)).unwrap();
    }
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
local sp=game:GetService('StarterPlayer')
for _,folder in {sp.StarterPlayerScripts,sp.StarterCharacterScripts} do
local script=Instance.new('LocalScript',folder)
script.Source='print(script.Parent.ClassName)'
end
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(
        r#"
local p=game.Players.LocalPlayer
local c=p.Character
print(c.Humanoid.Animator.ClassName,c.Head.Motor6D.Part0.Name,p:HasAppearanceLoaded())
p:LoadCharacter()
"#,
        "test",
        None,
    )
    .unwrap();
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        [
            "PlayerScripts",
            "Model",
            "Animator UpperTorso true",
            "Model"
        ]
    );
}

#[test]
pub(super) fn death_and_respawn() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.run_source(
        r#"
local ps=game.Players
ps.RespawnTime=0.05
local p=ps.LocalPlayer
local h=p.Character.Humanoid
h.HealthChanged:Connect(function(n) print('hp',n) end)
h.Died:Connect(function() print(h:GetState().Name) end)
p.CharacterAdded:Connect(function(c) print('alive',c.Humanoid.Health) end)
h:TakeDamage(40)
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_source(
        "game.Players.LocalPlayer.Character.Humanoid:TakeDamage(120)",
        "test",
        None,
    )
    .unwrap();
    for _ in 0..10 {
        rt.step(0.01);
    }
    assert_eq!(
        log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>(),
        ["hp 60", "hp 0", "Dead", "alive 100"]
    );
}

#[test]
pub(super) fn walking_jump_step_and_move_to() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local function block(size,pos)
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=size;b.Position=pos
end
block(Vector3.new(100,2,100),Vector3.new(0,-1,0))
block(Vector3.new(20,1,10),Vector3.new(15,.5,0))
game.StarterPlayer:SetAttribute('CharacterFeelPreset','roblox')
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(r#"
local c=game.Players.LocalPlayer.Character
local h=c.Humanoid
local root=c.PrimaryPart
local peak=0
local function frames(n) for _=1,n do task.wait();peak=math.max(peak,root.Position.Y) end end
frames(45);print('land',math.abs(root.Position.Y-3)<.1)
h:Move(Vector3.new(1,0,0));frames(30);print('walk',math.abs(root.Position.X-8)<.35,'step',math.abs(root.Position.Y-4)<.1)
h:Move(Vector3.new());peak=0;h.UseJumpPower=false;h.Jump=true;frames(55);print('jump',math.abs(peak-11.2)<.15,h:GetState().Name)
h.MoveToFinished:Connect(function(ok) print('goal',ok) end);h:MoveTo(Vector3.new(12,4,0))
"#,"test",None).unwrap();
    for _ in 0..165 {
        rt.step(1. / 60.);
    }
    assert_eq!(
        log.lines()
            .into_iter()
            .take(6)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        [
            "land true",
            "walk true step true",
            "jump true Running",
            "goal true"
        ]
    );
}

#[test]
pub(super) fn slope_and_disabled_jump() {
    let (rt, log) = rt();
    rt.run_source(
        r#"
local function block(cf)
local b=Instance.new('Part',workspace);b.Anchored=true;b.Size=Vector3.new(20,1,20);b.CFrame=cf
end
block(CFrame.new(-8,-.5,0));block(CFrame.new(11.5,2.8,0)*CFrame.Angles(0,0,math.rad(20)))
"#,
        "test",
        None,
    )
    .unwrap();
    rt.run_scripts();
    rt.run_source(r#"
local h=game.Players.LocalPlayer.Character.Humanoid
local function frames(n) for _=1,n do task.wait() end end
frames(40); h:SetStateEnabled(Enum.HumanoidStateType.Jumping,false);h.Jump=true;frames(5);print(h:GetState().Name)
h.Sit=true;frames(2);print(h:GetState().Name);h.Sit=false
h.MaxSlopeAngle=10;h:Move(Vector3.new(1,0,0));frames(20);print('blocked',h.RootPart.Position.X<3)
h.MaxSlopeAngle=30;frames(20);print('climb',h.RootPart.Position.Y>4)
"#,"test",None).unwrap();
    for _ in 0..92 {
        rt.step(1. / 60.);
    }
    assert_eq!(
        log.lines()
            .into_iter()
            .take(6)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        ["Running", "Seated", "blocked true", "climb true"]
    );
}

#[test]
pub(super) fn replaceable_controller() {
    for custom in [false, true] {
        let (rt, log) = rt();
        if custom {
            rt.run_source("local s=Instance.new('LocalScript',game.StarterPlayer.StarterPlayerScripts);s.Name='ControlScript';s.Source='print(42)'","test",None).unwrap();
        }
        rt.run_source(
            "game.StarterPlayer:SetAttribute('CharacterFeelPreset','roblox')",
            "test",
            None,
        )
        .unwrap();
        rt.run_scripts();
        rt.input("Keyboard", "W", "Begin", 0., 0., 0.).unwrap();
        rt.step(0.05);
        rt.run_source(
            "print(game.Players.LocalPlayer.Character.PrimaryPart.Position.Z < -0.6)",
            "test",
            None,
        )
        .unwrap();
        let lines = log.lines().into_iter().map(|l| l.text).collect::<Vec<_>>();
        assert_eq!(
            lines,
            if custom {
                vec!["42", "false"]
            } else {
                vec!["true"]
            }
        );
    }
}

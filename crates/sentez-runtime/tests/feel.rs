use sentez_project::{place, templates};
use sentez_runtime::Game;

fn spawn(preset: &str) -> Game {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(
        &g,
        &format!(
            "game:GetService('StarterPlayer'):SetAttribute('CharacterFeelPreset','{preset}')\ngame.Players.LocalPlayer:LoadCharacter()"
        ),
    );
    tick(&g, 1. / 60., 30);
    g
}

fn lua(g: &Game, src: &str) {
    g.runtime.run_source(src, "probe", None).unwrap();
}

fn tick(g: &Game, dt: f64, n: usize) {
    for _ in 0..n {
        g.tick(dt);
    }
}

fn key(g: &Game, k: &str, pressed: bool) {
    let phase = if pressed { "Begin" } else { "End" };
    g.runtime.input("Keyboard", k, phase, 0., 0., 0.).unwrap();
}

fn output(g: &Game) -> Vec<String> {
    g.log.lines().into_iter().map(|l| l.text).collect()
}

fn number(g: &Game, expr: &str) -> f64 {
    let before = output(g).len();
    lua(g, &format!("print({expr})"));
    output(g)[before..].last().unwrap().trim().parse().unwrap()
}

fn z(g: &Game) -> f64 {
    number(
        g,
        "game.Players.LocalPlayer.Character.PrimaryPart.Position.Z",
    )
}

const SPEED_PROBE: &str = r#"
local root=game.Players.LocalPlayer.Character.PrimaryPart
_G.last=root.Position.Z
_G.t=0
_G.reached=nil
_G.stopped=nil
_G.peak=0
game:GetService('RunService').Heartbeat:Connect(function(dt)
    local z=root.Position.Z
    local speed=math.abs(z-_G.last)/dt
    _G.last=z
    _G.t+=dt
    _G.peak=math.max(_G.peak,speed)
    if not _G.reached and speed>=_G.peak*0 + 0.99*game.Players.LocalPlayer.Character.Humanoid.WalkSpeed then _G.reached=_G.t end
end)
"#;

fn seconds_to_full_speed(preset: &str) -> f64 {
    let g = spawn(preset);
    lua(&g, SPEED_PROBE);
    key(&g, "W", true);
    tick(&g, 1. / 60., 60);
    number(&g, "_G.reached or -1")
}

fn seconds_to_stop(preset: &str) -> f64 {
    let g = spawn(preset);
    key(&g, "W", true);
    tick(&g, 1. / 60., 40);
    lua(
        &g,
        r#"
local root=game.Players.LocalPlayer.Character.PrimaryPart
_G.last,_G.t,_G.stop=root.Position.Z,0,nil
game:GetService('RunService').Heartbeat:Connect(function(dt)
    local z=root.Position.Z
    _G.t+=dt
    if not _G.stop and math.abs(z-_G.last)/dt<0.5 then _G.stop=_G.t end
    _G.last=z
end)"#,
    );
    key(&g, "W", false);
    tick(&g, 1. / 60., 60);
    number(&g, "_G.stop or -1")
}

#[test]
fn acceleration_time_follows_the_preset() {
    let third = seconds_to_full_speed("third_person");
    let classic = seconds_to_full_speed("roblox");
    println!("full speed: third_person {third:.4}s, roblox {classic:.4}s");
    assert!(
        (0.14..=0.25).contains(&third),
        "16 studs/s at 90 studs/s^2 is ~0.18 s, got {third}"
    );
    assert!(
        classic > 0.0 && classic <= 0.05,
        "instant preset, got {classic}"
    );
}

#[test]
fn deceleration_time_follows_the_preset() {
    let third = seconds_to_stop("third_person");
    let classic = seconds_to_stop("roblox");
    println!("stop: third_person {third:.4}s, roblox {classic:.4}s");
    assert!(
        (0.08..=0.2).contains(&third),
        "16 studs/s at 120 studs/s^2 is ~0.13 s, got {third}"
    );
    assert!(classic <= 0.05, "got {classic}");
}

#[test]
fn same_distance_for_fixed_and_variable_frame_times() {
    let run = |dt: f64| {
        let g = spawn("third_person");
        let start = z(&g);
        key(&g, "W", true);
        tick(&g, dt, (1.0 / dt).round() as usize);
        (start - z(&g)).abs()
    };
    let (a, b, c) = (run(1. / 30.), run(1. / 60.), run(1. / 120.));
    println!("1s walk: 30Hz {a:.4}, 60Hz {b:.4}, 120Hz {c:.4}");
    assert!((a - b).abs() < 1e-3 && (b - c).abs() < 1e-3, "{a} {b} {c}");
    assert!(b > 10.0, "character must actually move: {b}");
    let uneven = {
        let g = spawn("third_person");
        let start = z(&g);
        key(&g, "W", true);
        let mut t = 0.0;
        let mut k = 0;
        while t < 1.0 {
            let dt = [0.004, 0.031, 0.016, 0.009][k % 4];
            g.tick(dt);
            t += dt;
            k += 1;
        }
        ((start - z(&g)).abs(), t)
    };
    let expected = b * uneven.1;
    assert!(
        (uneven.0 - expected).abs() < 0.6,
        "uneven frames {} vs {expected}",
        uneven.0
    );
}

const LEDGE: &str = r#"
local ledge=Instance.new('Part',workspace)
ledge.Anchored=true
ledge.Size=Vector3.new(20,1,10)
ledge.Position=Vector3.new(0,200.5,0)
local p=game.Players.LocalPlayer
local c=p.Character
local h=c.Humanoid
local root=c.PrimaryPart
local height=h.HipHeight+root.Size.Y/2
_G.height=height
c:PivotTo(CFrame.new(0,201+height+%DROP%,0))
_G.frame,_G.jumps,_G.firstAir=0,0,nil
h.StateChanged:Connect(function(_,new)
    if new==Enum.HumanoidStateType.Freefall and not _G.firstAir then _G.firstAir=_G.frame end
    if new==Enum.HumanoidStateType.Jumping then _G.jumps+=1 end
end)
game:GetService('RunService').Heartbeat:Connect(function()
    _G.frame+=1
    if _G.firstAir and _G.frame==_G.firstAir+%PRESS% then h.Jump=true end
end)
"#;

fn jumps_after(preset: &str, drop: f64, press_frames_after_leaving: u32) -> f64 {
    let g = spawn(preset);
    lua(
        &g,
        &LEDGE
            .replace("%DROP%", &drop.to_string())
            .replace("%PRESS%", &press_frames_after_leaving.to_string()),
    );
    tick(&g, 1. / 60., 70);
    number(&g, "_G.jumps")
}

#[test]
fn coyote_time_allows_a_late_jump_only_in_its_window() {
    let early = jumps_after("third_person", 3.0, 3);
    let late = jumps_after("third_person", 3.0, 8);
    let classic = jumps_after("roblox", 3.0, 3);
    println!(
        "jumps: third_person@0.05s {early}, third_person@0.13s {late}, roblox@0.05s {classic}"
    );
    assert_eq!(
        early, 1.0,
        "0.05 s after leaving the ground is inside the 0.12 s window"
    );
    assert_eq!(classic, 0.0, "roblox preset has no coyote time");
    assert_eq!(
        late, 1.0,
        "the press at 0.13 s is buffered and fires on landing"
    );
}

#[test]
fn jump_buffer_fires_on_landing_and_expires() {
    let buffered = jumps_after("third_person", 3.0, 9);
    let expired = jumps_after("third_person", 12.0, 9);
    let classic = jumps_after("roblox", 3.0, 9);
    println!("jumps: buffered {buffered}, pressed 0.5 s early {expired}, roblox {classic}");
    assert_eq!(buffered, 1.0);
    assert_eq!(classic, 0.0);
    assert_eq!(
        expired, 0.0,
        "a press far above the ground is forgotten after 0.1 s"
    );
}

fn steady_speed(g: &Game) -> f64 {
    tick(g, 1. / 60., 30);
    let start = z(g);
    tick(g, 1. / 60., 15);
    (z(g) - start).abs() * 4.
}

#[test]
fn classic_reference_and_tps_gaits_blur_and_disable() {
    let classic = spawn("roblox_classic");
    key(&classic, "W", true);
    assert!((steady_speed(&classic) - 16.).abs() < 0.01);
    key(&classic, "LeftShift", true);
    assert!((steady_speed(&classic) - 8.).abs() < 0.01);
    let g = spawn("tps_shoulder");
    key(&g, "W", true);
    key(&g, "X", true);
    assert!((steady_speed(&g) - 20.).abs() < 0.01);
    key(&g, "C", true);
    assert!((steady_speed(&g) - 5.).abs() < 0.01);
    lua(
        &g,
        "assert(game.Players.LocalPlayer.Character.Humanoid:GetAttribute('Crouching'))",
    );
    g.runtime.input("Blur", "", "End", 0., 0., 0.).unwrap();
    assert!(steady_speed(&g) < 0.01);
    lua(&g,"_G.ctrl=require(game.Players.LocalPlayer.PlayerScripts.PlayerModule):GetControls(); _G.ctrl.Disable()");
    key(&g, "W", true);
    assert!(steady_speed(&g) < 0.01);
    lua(&g, "_G.ctrl.Enable()");
    key(&g, "W", false);
    key(&g, "W", true);
    assert!((steady_speed(&g) - 16.).abs() < 0.01);
}

#[test]
fn air_accelerates_slower_and_facing_converges() {
    let measure = |jump| {
        let g = spawn("tps_shoulder");
        if jump {
            key(&g, "Space", true);
            tick(&g, 1. / 60., 5);
        }
        let start = z(&g);
        key(&g, "W", true);
        tick(&g, 1. / 60., 6);
        (z(&g) - start).abs()
    };
    let air = measure(true);
    assert!(air > 0.01 && air < measure(false) * 0.6, "air {air}");
    let g = spawn("tps_shoulder");
    key(&g, "D", true);
    let x = "game.Players.LocalPlayer.Character.PrimaryPart.CFrame.LookVector.X";
    tick(&g, 1. / 60., 3);
    let early = number(&g, x);
    tick(&g, 1. / 60., 30);
    assert!(
        (0.01..0.99).contains(&early) && number(&g, x) > 0.99,
        "early {early}"
    );
    lua(
        &g,
        "game.Players.LocalPlayer.Character.Humanoid:SetAttribute('Strafing',true)",
    );
    tick(&g, 1. / 60., 2);
    assert!(number(&g, x).abs() < 0.01);
}

#[test]
fn low_step_is_walkable_but_high_step_blocks() {
    let distance = |height: f64| {
        let g = spawn("tps_shoulder");
        lua(
            &g,
            &format!(
                r#"local c=game.Players.LocalPlayer.Character
local r=c.PrimaryPart
local floor=r.Position.Y-r.Size.Y/2-c.Humanoid.HipHeight
local p=Instance.new('Part',workspace)
p.Anchored=true;p.Size=Vector3.new(12,{height},10)
p.Position=Vector3.new(r.Position.X,floor+{height}/2,r.Position.Z-8)"#
            ),
        );
        let start = z(&g);
        key(&g, "W", true);
        tick(&g, 1. / 60., 40);
        (z(&g) - start).abs()
    };
    let (low, high) = (distance(0.6), distance(1.6));
    assert!(low > 6. && high < 3.2, "low {low}, high {high}");
}

#[test]
fn speed_is_walk_speed_alone_and_attributes_change_nothing_in_the_engine() {
    let g = spawn("tps_shoulder");
    key(&g, "W", true);
    lua(
        &g,
        "local h=game.Players.LocalPlayer.Character.Humanoid; h.WalkSpeed=10
         _G.c=game:GetService('RunService').PreSimulation:Connect(function() h:SetAttribute('Sprinting',true) end)",
    );
    assert!((steady_speed(&g) - 10.).abs() < 0.01);
}

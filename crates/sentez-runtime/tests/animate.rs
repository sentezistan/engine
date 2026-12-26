//! The default Animate script drives the mannequin from Humanoid state and ground speed.

use sentez_dom::starters;
use sentez_project::{place, templates};
use sentez_runtime::Game;

const PROBE: &str = r#"
local c = game.Players.LocalPlayer.Character
local humanoid = c.Humanoid
_G.c, _G.humanoid = c, humanoid
function _G.weights()
    local w = {}
    for _, t in humanoid:GetPlayingAnimationTracks() do
        w[t.Animation.AnimationId:match('[^/]+$')] = t.WeightCurrent
    end
    return w
end
function _G.show()
    local names = {}
    for name, w in _G.weights() do if w > 0.05 then table.insert(names, name) end end
    table.sort(names)
    return table.concat(names, ',')
end
function _G.moved()
    local n = 0
    for _, b in c:GetDescendants() do
        if b:IsA('Bone') and b.Transform ~= CFrame.new() then n += 1 end
    end
    return n
end
"#;

fn baseplate() -> sentez_dom::DataModel {
    templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap()
}

fn game(dm: &sentez_dom::DataModel) -> Game {
    let g = Game::from_json(&place::to_json(dm).unwrap()).unwrap();
    g.start();
    lua(&g, PROBE);
    g
}

fn lua(g: &Game, src: &str) {
    let src = format!("local c, humanoid = _G.c, _G.humanoid\n{src}");
    g.runtime.run_source(&src, "probe", None).unwrap();
}

fn frames(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}

fn last(g: &Game) -> String {
    g.log.lines().last().unwrap().text.trim().to_owned()
}

fn ask(g: &Game, expr: &str) -> String {
    lua(g, &format!("print({expr})"));
    last(g)
}

fn key(g: &Game, k: &str, pressed: bool) {
    let phase = if pressed { "Begin" } else { "End" };
    g.runtime.input("Keyboard", k, phase, 0., 0., 0.).unwrap();
}

#[test]
fn standing_still_plays_idle_and_moving_blends_in_the_walk_and_jog_bands() {
    let g = game(&baseplate());
    frames(&g, 60);
    assert_eq!(ask(&g, "_G.show()"), "Idle_Loop");
    assert!(ask(&g, "_G.moved()").parse::<usize>().unwrap() > 10);
    key(&g, "W", true);
    frames(&g, 90);
    let moving = ask(&g, "_G.show()");
    assert!(
        moving.contains("Jog_Fwd_Loop") || moving.contains("Walk_Loop"),
        "{moving}"
    );
    assert!(!moving.contains("Idle_Loop"), "{moving}");
    key(&g, "W", false);
    frames(&g, 90);
    assert_eq!(ask(&g, "_G.show()"), "Idle_Loop");
}

#[test]
fn locomotion_weights_change_smoothly_at_a_steady_speed() {
    let g = game(&baseplate());
    key(&g, "W", true);
    frames(&g, 120);
    lua(
        &g,
        "_G.jump = 0; local last = _G.weights()
        game:GetService('RunService').Heartbeat:Connect(function()
            local now = _G.weights()
            for k, w in now do _G.jump = math.max(_G.jump, math.abs(w - (last[k] or 0))) end
            last = now
        end)",
    );
    frames(&g, 120);
    let jump: f64 = ask(&g, "_G.jump").parse().unwrap();
    assert!(jump < 0.15, "weights jumped by {jump}");
}

#[test]
fn jumping_falling_and_landing_pick_their_clips() {
    let g = game(&baseplate());
    frames(&g, 30);
    lua(
        &g,
        "_G.seen = {}
        c.Humanoid.StateChanged:Connect(function(_, s) _G.seen[#_G.seen + 1] = s.Name .. '=' .. _G.show() end)
        c.Humanoid.Jump = true",
    );
    frames(&g, 20);
    let jump = ask(&g, "_G.show()");
    assert!(
        jump.contains("Jump_Start") || jump.contains("Jump_Loop"),
        "{jump}"
    );
    frames(&g, 80);
    let seen = ask(&g, "table.concat(_G.seen, ' ')");
    assert!(seen.contains("Landed"), "{seen}");
    frames(&g, 90);
    assert_eq!(ask(&g, "_G.show()"), "Idle_Loop");
}

#[test]
fn seated_and_dead_states_play_and_death_holds_its_pose() {
    let g = game(&baseplate());
    frames(&g, 30);
    lua(&g, "c.Humanoid.Sit = true");
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Sitting_Idle_Loop");
    lua(&g, "c.Humanoid.Sit = false");
    frames(&g, 40);
    lua(
        &g,
        "game.Players.CharacterAutoLoads = false; c.Humanoid.Health = 0",
    );
    frames(&g, 30);
    assert_eq!(ask(&g, "_G.show()"), "Death01");
    frames(&g, 600);
    assert_eq!(ask(&g, "_G.show()"), "Death01");
    assert!(ask(&g, "_G.moved()").parse::<usize>().unwrap() > 10);
}

#[test]
fn crouching_attribute_switches_the_locomotion_set() {
    let g = game(&baseplate());
    frames(&g, 30);
    lua(&g, "c.Humanoid:SetAttribute('Crouching', true)");
    frames(&g, 60);
    assert_eq!(ask(&g, "_G.show()"), "Crouch_Idle_Loop");
}

#[test]
fn deleting_animate_leaves_a_working_character_without_animation() {
    let mut dm = baseplate();
    let container = starters::container(&dm, true).unwrap();
    dm.destroy(starters::existing(&dm, container, "Animate").unwrap());
    let g = game(&dm);
    key(&g, "W", true);
    frames(&g, 90);
    assert_eq!(ask(&g, "_G.moved()"), "0");
    assert_eq!(ask(&g, "#humanoid:GetPlayingAnimationTracks()"), "0");
    assert_eq!(
        ask(
            &g,
            "c.PrimaryPart.Position.Z < -1 or c.PrimaryPart.Position.Z > 1"
        ),
        "true"
    );
    starters::restore(&mut dm, container).unwrap();
    let restored = game(&dm);
    frames(&restored, 30);
    assert_eq!(
        ask(&restored, "#humanoid:GetPlayingAnimationTracks()>0"),
        "true"
    );
}

fn dance_pose(with_animate: bool) -> String {
    let mut dm = baseplate();
    if !with_animate {
        let container = starters::container(&dm, true).unwrap();
        dm.destroy(starters::existing(&dm, container, "Animate").unwrap());
    }
    let g = game(&dm);
    frames(&g, 30);
    lua(
        &g,
        "local a = Instance.new('Animation'); a.AnimationId = 'sentez://anim/Dance_Loop'
        local t = humanoid:LoadAnimation(a); t.Priority = Enum.AnimationPriority.Idle; t:Play(0)",
    );
    frames(&g, 30);
    ask(
        &g,
        "tostring(c:FindFirstChild('thigh_l', true).Transform) .. tostring(c:FindFirstChild('upperarm_r', true).Transform)",
    )
}

#[test]
fn a_user_track_above_core_overrides_animate() {
    let alone = dance_pose(false);
    assert!(alone.len() > 20, "{alone}");
    assert_eq!(alone, dance_pose(true));
}

#[test]
fn module_scripts_in_starter_character_scripts_can_be_required_by_character_scripts() {
    let mut dm = baseplate();
    let container = starters::container(&dm, true).unwrap();
    for (class, name, source) in [
        ("ModuleScript", "Shared", "return { answer = 42 }"),
        (
            "LocalScript",
            "User",
            "print(require(script.Parent.Shared).answer)",
        ),
    ] {
        let id = dm.create(class).unwrap();
        dm.set_property(id, "Name", sentez_types::Variant::String(name.into()))
            .unwrap();
        dm.set_property(id, "Source", sentez_types::Variant::String(source.into()))
            .unwrap();
        dm.set_parent(id, Some(container)).unwrap();
    }
    let g = game(&dm);
    frames(&g, 5);
    assert!(g.log.lines().iter().any(|l| l.text.trim() == "42"));
}

#[test]
fn animation_slots_follow_live_edits_and_fall_back_after_removal() {
    let g = game(&baseplate());
    frames(&g, 60);
    lua(
        &g,
        r#"
        local slot = Instance.new('StringValue')
        slot.Name = 'idle'
        local disabled = Instance.new('Animation',slot)
        disabled.AnimationId = 'sentez://anim/Jump_Loop'
        local weight = Instance.new('NumberValue',disabled)
        weight.Name = 'Weight'
        weight.Value = 0
        local clip = Instance.new('Animation',slot)
        clip.AnimationId = 'sentez://anim/Dance_Loop'
        _G.override = clip
        slot.Parent = c.Animate
    "#,
    );
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Dance_Loop");
    lua(&g, "_G.override.AnimationId='sentez://anim/Driving_Loop'");
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Driving_Loop");
    lua(&g, "c.Animate.idle:Destroy()");
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Idle_Loop");
}

#[test]
fn active_seated_animation_reloads_when_the_slot_changes() {
    let g = game(&baseplate());
    frames(&g, 30);
    lua(&g, "humanoid.Sit = true");
    frames(&g, 40);
    lua(
        &g,
        r#"
        local slot = Instance.new('StringValue', c.Animate)
        slot.Name = 'sit'
        local clip = Instance.new('Animation', slot)
        clip.AnimationId = 'sentez://anim/Driving_Loop'
    "#,
    );
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Driving_Loop");
    lua(&g, "c.Animate.sit.Animation.Parent = nil");
    frames(&g, 40);
    assert_eq!(ask(&g, "_G.show()"), "Sitting_Idle_Loop");
}

#[test]
fn a_short_fall_cannot_replace_a_later_seated_track() {
    let g = game(&baseplate());
    frames(&g, 20);
    lua(
        &g,
        "humanoid:ChangeState(Enum.HumanoidStateType.Freefall); humanoid.Sit=true",
    );
    frames(&g, 30);
    assert!(ask(&g, "_G.show()").contains("Sitting_Idle_Loop"));
}

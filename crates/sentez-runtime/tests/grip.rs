//! Tool grips, joint following and the default character's pose on a floor.

use sentez_project::{place, templates};
use sentez_runtime::Game;

const PROBE: &str = r#"
local c = game.Players.LocalPlayer.Character
_G.c = c
function _G.bone(name)
    for _, b in c:GetDescendants() do
        if b:IsA('Bone') and b.Name == name then return b end
    end
end
function _G.tool(name, handle)
    local t = Instance.new('Tool')
    t.Name = name
    local h = Instance.new('Part')
    h.Name = handle or 'Handle'
    h.Size = Vector3.new(0.4, 0.4, 2)
    h.CanCollide = false
    h.Parent = t
    t.Parent = game.Players.LocalPlayer.Backpack
    return t
end
"#;

fn game() -> Game {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    lua(&g, PROBE);
    frames(&g, 60);
    g
}

fn lua(g: &Game, src: &str) {
    let src = format!("local c = _G.c\n{src}");
    g.runtime.run_source(&src, "probe", None).unwrap();
}

fn ask(g: &Game, expr: &str) -> String {
    lua(g, &format!("print({expr})"));
    g.log.lines().last().unwrap().text.trim().to_owned()
}

fn frames(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}

fn key(g: &Game, k: &str, pressed: bool) {
    let phase = if pressed { "Begin" } else { "End" };
    g.runtime.input("Keyboard", k, phase, 0., 0., 0.).unwrap();
}

/// Height of a bone of the current character, as the renderer poses it.
fn bone_y(g: &Game, name: &str) -> f32 {
    let dm = g.dm.borrow();
    let workspace = dm.find_service("Workspace").unwrap();
    let bone = dm
        .descendants(workspace)
        .into_iter()
        .find(|&id| dm.name(id) == name && dm.is_a(id, "Bone"))
        .unwrap();
    sentez_render::bone_world(&dm, bone, None)
        .unwrap()
        .position
        .y
}

/// In the bind (T) pose the hands are level with the shoulders.
fn assert_arms_down(g: &Game, when: &str) {
    for side in ["l", "r"] {
        let drop = bone_y(g, &format!("upperarm_{side}")) - bone_y(g, &format!("hand_{side}"));
        assert!(drop > 0.2, "{when}: arm {side} hangs only {drop} below");
    }
}

#[test]
fn the_default_character_never_shows_the_bind_pose_on_a_floor() {
    let g = game();
    assert_arms_down(&g, "idle");
    key(&g, "W", true);
    for i in 0..60 {
        frames(&g, 1);
        assert_arms_down(&g, &format!("walk {i}"));
    }
    key(&g, "W", false);
    frames(&g, 30);
    key(&g, "Space", true);
    frames(&g, 2);
    key(&g, "Space", false);
    for i in 0..90 {
        frames(&g, 1);
        assert_arms_down(&g, &format!("jump {i}"));
    }
    lua(&g, "c:PivotTo(c:GetPivot() + Vector3.new(0, 40, 0))");
    for i in 0..150 {
        frames(&g, 1);
        assert_arms_down(&g, &format!("fall {i}"));
    }
    lua(&g, "c.Humanoid.Health = 0");
    frames(&g, 60);
    lua(&g, "game.Players.LocalPlayer:LoadCharacter()");
    frames(&g, 45);
    lua(&g, PROBE);
    assert_arms_down(&g, "respawn");
    lua(&g, "game.Players.LocalPlayer:LoadCharacter()");
    frames(&g, 2);
    assert_arms_down(&g, "first frames after spawn");
}

fn gap(g: &Game) -> f32 {
    let hand = {
        let dm = g.dm.borrow();
        let workspace = dm.find_service("Workspace").unwrap();
        let all = dm.descendants(workspace);
        let bone = all
            .iter()
            .copied()
            .find(|&id| dm.name(id) == "hand_r" && dm.is_a(id, "Bone"))
            .unwrap();
        sentez_render::bone_world(&dm, bone, None).unwrap().position
    };
    let text = ask(g, "tostring(_G.t.Handle.Position)").replace(' ', "");
    let v: Vec<f32> = text.split(',').map(|n| n.parse().unwrap()).collect();
    ((v[0] - hand.x).powi(2) + (v[1] - hand.y).powi(2) + (v[2] - hand.z).powi(2)).sqrt()
}

#[test]
fn an_equipped_handle_stays_in_the_animated_hand_until_it_is_released() {
    let g = game();
    lua(
        &g,
        "_G.t = _G.tool('Stick') _G.t.Equipped:Connect(function() _G.seen = c:FindFirstChild('RightGrip') ~= nil end) c.Humanoid:EquipTool(_G.t)",
    );
    assert_eq!(ask(&g, "_G.seen"), "true");
    frames(&g, 5);
    assert!(gap(&g) < 0.8, "{}", gap(&g));
    key(&g, "W", true);
    for _ in 0..40 {
        frames(&g, 1);
        assert!(gap(&g) < 0.8, "{}", gap(&g));
    }
    key(&g, "W", false);
    lua(&g, "c.Humanoid:UnequipTools()");
    frames(&g, 2);
    assert_eq!(ask(&g, "c:FindFirstChild('RightGrip')"), "nil");
    assert_eq!(
        ask(&g, "_G.t.Handle:FindFirstChild('RightGripAttachment')"),
        "nil"
    );
    assert_eq!(
        ask(
            &g,
            "_G.bone('hand_r'):FindFirstChild('RightGripAttachment')"
        ),
        "nil"
    );
}

#[test]
fn a_grip_removed_by_a_script_is_not_put_back_and_death_releases_it() {
    let g = game();
    lua(&g, "_G.t = _G.tool('Stick') _G.t.Parent = c");
    frames(&g, 3);
    assert_eq!(
        ask(&g, "c:FindFirstChild('RightGrip').ClassName"),
        "RigidConstraint"
    );
    lua(&g, "c.RightGrip:Destroy()");
    frames(&g, 10);
    assert_eq!(ask(&g, "c:FindFirstChild('RightGrip')"), "nil");
    lua(&g, "c.Humanoid:UnequipTools()");
    frames(&g, 2);
    lua(&g, "c.Humanoid:EquipTool(_G.t)");
    frames(&g, 2);
    assert_ne!(ask(&g, "c:FindFirstChild('RightGrip')"), "nil");
    lua(&g, "c.Humanoid.Health = 0");
    frames(&g, 3);
    assert_eq!(ask(&g, "c:FindFirstChild('RightGrip')"), "nil");
}

#[test]
fn grip_properties_offset_the_handle() {
    let g = game();
    lua(
        &g,
        "_G.t = _G.tool('Stick') _G.t.GripPos = Vector3.new(0, 0, 3)",
    );
    assert_eq!(ask(&g, "_G.t.Grip.Position"), "0, 0, 3");
    assert_eq!(ask(&g, "_G.t.GripForward"), "0, 0, -1");
    lua(&g, "c.Humanoid:EquipTool(_G.t)");
    frames(&g, 3);
    assert!((gap(&g) - 3.0).abs() < 0.8, "{}", gap(&g));
}

#[test]
fn number_keys_switch_tools_and_backspace_drops_one() {
    let g = game();
    lua(&g, "_G.a = _G.tool('A') _G.b = _G.tool('B')");
    let held = "c:FindFirstChildOfClass('Tool')";
    let press = |k: &str| {
        key(&g, k, true);
        frames(&g, 2);
        key(&g, k, false);
        frames(&g, 2);
    };
    press("One");
    assert_eq!(ask(&g, held), "A");
    press("Two");
    assert_eq!(ask(&g, held), "B");
    press("Two");
    assert_eq!(ask(&g, held), "nil");
    press("One");
    press("Backspace");
    assert_eq!(ask(&g, held), "nil");
    assert_eq!(ask(&g, "_G.a.Parent"), "Workspace");
    assert_eq!(ask(&g, "c:FindFirstChild('RightGrip')"), "nil");
}

#[test]
fn switching_tools_with_the_button_held_waits_for_a_new_press() {
    let g = game();
    lua(
        &g,
        "_G.count = {A=0, B=0} for _, n in {'A','B'} do local t = _G.tool(n) t.Activated:Connect(function() _G.count[n] += 1 end) _G[n] = t end c.Humanoid:EquipTool(_G.A)",
    );
    let button = |phase: &str| {
        g.runtime
            .input("MouseButton1", "Unknown", phase, 1., 1., 0.)
            .unwrap();
        frames(&g, 2);
    };
    button("Begin");
    lua(&g, "c.Humanoid:EquipTool(_G.B)");
    frames(&g, 3);
    assert_eq!(ask(&g, "_G.count.A .. ',' .. _G.count.B"), "1,0");
    button("End");
    button("Begin");
    button("End");
    assert_eq!(ask(&g, "_G.count.A .. ',' .. _G.count.B"), "1,1");
}

#[test]
fn a_script_can_carry_any_part_on_a_bone_without_a_tool() {
    let g = game();
    lua(
        &g,
        "local p = Instance.new('Part') p.Name = 'Hat' p.CanCollide = false p.Parent = c
         local a0 = Instance.new('Attachment', _G.bone('Head'))
         local a1 = Instance.new('Attachment', p)
         local r = Instance.new('RigidConstraint') r.Attachment0 = a0 r.Attachment1 = a1 r.Parent = p",
    );
    frames(&g, 5);
    let y: f32 = ask(&g, "c.Hat.Position.Y").parse().unwrap();
    assert!((y - bone_y(&g, "Head")).abs() < 0.1, "{y}");
}

#[test]
fn a_respawned_character_does_not_return_to_the_bind_pose() {
    let g = game();
    for life in 0..3 {
        lua(&g, "game.Players.RespawnTime = 0.1 c.Humanoid.Health = 0");
        frames(&g, 90);
        lua(&g, "_G.c = game.Players.LocalPlayer.Character");
        assert_eq!(ask(&g, "c.Humanoid.Health > 0"), "true");
        assert_arms_down(&g, &format!("respawn {life}"));
    }
}

/// No floor: the character spawns falling and never passes through a locomotion blend first.
#[test]
fn a_character_that_spawns_in_the_air_is_posed_from_the_first_frames() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.runtime
        .run_source(
            "for _, p in workspace:GetDescendants() do if p:IsA('BasePart') then p:Destroy() end end",
            "probe",
            None,
        )
        .unwrap();
    g.start();
    // The Animate script starts on the first step; from the next one the body must be posed.
    frames(&g, 2);
    for i in 0..30 {
        frames(&g, 1);
        assert_arms_down(&g, &format!("falling, frame {i}"));
    }
}

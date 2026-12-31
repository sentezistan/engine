use super::*;

#[test]
fn model_detector_tracks_hover_buttons_range_and_focus_loss() {
    let g = start(&baseplate());
    frames(&g, 45);
    g.runtime.viewport(800., 600., 0., 0., 0.).unwrap();
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local cam = workspace.CurrentCamera
cam.CameraType = Enum.CameraType.Scriptable
local center = p.Character.PrimaryPart.Position + Vector3.new(0, 4, 0)
cam.CFrame = CFrame.lookAt(center + Vector3.new(0, 0, 10), center)
local model = Instance.new("Model", workspace)
local part = Instance.new("Part", model)
part.Anchored = true
part.Size = Vector3.new(4, 4, 1)
part.Position = center
local detector = Instance.new("ClickDetector", model)
_G.detector = detector
_G.part = part
detector.CursorIconContent = "alternate.png"
detector.CursorIcon = "pointer.png"
for _, event in ipairs({"MouseHoverEnter", "MouseHoverLeave", "MouseClick", "RightMouseClick"}) do
    detector[event]:Connect(function(player)
        assert(player == p)
        print(event)
    end)
end
"#,
    );
    let send = |kind, phase| {
        g.runtime
            .input(kind, "Unknown", phase, 400., 300., 0.)
            .unwrap();
    };
    send("MouseMovement", "Change");
    send("MouseMovement", "Change");
    send("MouseButton1", "Begin");
    send("MouseButton1", "End");
    send("MouseButton2", "Begin");
    send("MouseButton2", "End");
    lua(&g, "_G.detector.MaxActivationDistance = 1");
    send("MouseButton1", "Begin");
    send("MouseButton1", "End");
    lua(&g, "_G.detector.MaxActivationDistance = 32");
    send("MouseMovement", "Change");
    let center = Some(sentez_types::Vector2::new(400., 300.));
    assert_eq!(
        g.runtime.detector_cursor(center, true).unwrap().as_deref(),
        Some("pointer.png")
    );
    lua(&g, "_G.detector.CursorIcon = ''");
    assert_eq!(
        g.runtime.detector_cursor(center, false).unwrap().as_deref(),
        Some("alternate.png")
    );
    lua(&g, "_G.part.Position += Vector3.new(40,0,0)");
    assert_eq!(g.runtime.detector_cursor(center, true).unwrap(), None);
    send("Blur", "End");
    assert_eq!(
        all_lines(&g),
        [
            "MouseHoverEnter",
            "MouseClick",
            "RightMouseClick",
            "MouseHoverLeave",
            "MouseHoverEnter",
            "MouseHoverLeave"
        ]
    );
}

#[test]
fn orbit_camera_clears_an_off_axis_edge_and_restores_zoom() {
    let g = start(&baseplate());
    frames(&g, 60);
    lua(
        &g,
        r#"
local cam = workspace.CurrentCamera
local arm = cam.CFrame.Position - cam.Focus.Position
_G.fullZoom = arm.Magnitude
local edge = Instance.new("Part", workspace)
edge.Name = "CameraEdge"
edge.Anchored = true
edge.Size = Vector3.new(0.2, 12, 0.5)
edge.Position = cam.Focus.Position + arm * 0.5 + Vector3.new(0.3, 0, 0)
"#,
    );
    frames(&g, 3);
    lua(
        &g,
        r#"
local cam = workspace.CurrentCamera
assert((cam.CFrame.Position - cam.Focus.Position).Magnitude < _G.fullZoom * 0.6)
workspace.CameraEdge.CanCollide = false
print("controls ready")
"#,
    );
    assert_eq!(last_line(&g), "controls ready");
    frames(&g, 3);
    lua(
        &g,
        r#"
local cam = workspace.CurrentCamera
assert(math.abs((cam.CFrame.Position - cam.Focus.Position).Magnitude - _G.fullZoom) < 0.01)
print("controls verified")
"#,
    );
    assert_eq!(last_line(&g), "controls verified");
}

#[test]
pub(super) fn newest_action_can_unbind_itself_and_blur_clears_keys() {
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

#[test]
fn custom_target_releases_character_and_clears_held_input_on_destroy() {
    let g = start(&baseplate());
    key(&g, "W", true);
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
local h = p.Character.Humanoid
assert(c:GetTarget() == p.Character and h.MoveDirection.Magnitude > 0)
local old = Instance.new("Model", workspace)
local selected = Instance.new("Part", workspace)
selected.Anchored = true
selected.Position = Vector3.new(40, 10, 0)
c:SetTarget(old)
assert(h.MoveDirection.Magnitude == 0 and c:GetMoveVector().Magnitude == 0)
c:SetTarget(selected)
old:Destroy()
assert(not pcall(function() c:SetTarget(42) end))
_G.selected = selected
"#,
    );
    key(&g, "W", false);
    key(&g, "D", true);
    key(&g, "Space", true);
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
assert(c:GetTarget() == _G.selected and c:GetMoveVector().X > 0.99)
assert(c:IsJumpHeld() and p.Character.Humanoid.MoveDirection.Magnitude == 0)
_G.selected.Position += c:GetMoveVector()
assert(_G.selected.Position.X == 41)
_G.selected:Destroy()
"#,
    );
    frames(&g, 2);
    lua(
        &g,
        r#"
local p = game.Players.LocalPlayer
local c = require(p.PlayerScripts.PlayerModule):GetControls()
assert(c:GetTarget() == p.Character and not c:IsJumpHeld())
assert(c:GetMoveVector().Magnitude == 0)
"#,
    );
    key(&g, "D", false);
    key(&g, "Space", false);
    key(&g, "W", true);
    frames(&g, 2);
    let resumed = "assert(game.Players.LocalPlayer.Character.Humanoid.MoveDirection.Magnitude > 0)";
    lua(&g, resumed);
}

#[test]
pub(super) fn controls_enable_false_stops_input_and_can_rebind() {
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
pub(super) fn controls_report_input_separately_from_world_direction() {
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
pub(super) fn controls_repeated_disable_preserves_scripted_motion() {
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
pub(super) fn shoulder_camera_accepts_root_without_primary_part() {
    let g = start(&baseplate());
    frames(&g, 2);
    let before = all_lines(&g);
    lua(&g, "local c=game.Players.LocalPlayer.Character; assert(c.Humanoid.RootPart); c.PrimaryPart=nil");
    frames(&g, 3);
    assert_eq!(all_lines(&g), before);
}

#[test]
pub(super) fn shoulder_camera_releases_and_recovers_mouse_on_subject_change() {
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
pub(super) fn tool_equip_switch_activation_and_unequip() {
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
pub(super) fn default_controls_respect_manual_tool_activation_and_focus_loss() {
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
pub(super) fn controlled_parts_keep_script_anchoring() {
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

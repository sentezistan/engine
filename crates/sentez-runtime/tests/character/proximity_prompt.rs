use super::*;

fn press(g: &Game, down: bool) {
    key(g, "E", down);
}

#[test]
fn prompt_hold_cancels_and_completes_once_per_press() {
    let g = start(&baseplate());
    frames(&g, 60);
    lua(
        &g,
        r#"
local root = game.Players.LocalPlayer.Character.PrimaryPart
local part = Instance.new("Part", workspace)
part.Anchored = true
part.CanCollide = false
part.Position = root.Position + Vector3.new(4, 0, 0)
local attach = Instance.new("Attachment", part)
attach.Position = Vector3.new(-3, 0, 0)
local p = Instance.new("ProximityPrompt", attach)
p.RequiresLineOfSight = false
p.MaxActivationDistance = 2
p.HoldDuration = 0.1
_G.prompt = p
for _, name in ipairs({"PromptButtonHoldBegan", "PromptButtonHoldEnded", "Triggered", "TriggerEnded"}) do
    p[name]:Connect(function(player)
        assert(player == game.Players.LocalPlayer)
        print(name)
    end)
end
"#,
    );
    press(&g, true);
    frames(&g, 2);
    press(&g, false);
    press(&g, true);
    press(&g, true);
    frames(&g, 12);
    press(&g, false);
    assert_eq!(
        all_lines(&g),
        [
            "PromptButtonHoldBegan",
            "PromptButtonHoldEnded",
            "PromptButtonHoldBegan",
            "PromptButtonHoldEnded",
            "Triggered",
            "TriggerEnded",
        ]
    );
    lua(&g, "_G.prompt:InputHoldBegin(); _G.prompt.Enabled = false");
    frames(&g, 10);
    lua(&g, "_G.prompt:InputHoldEnd()");
    assert_eq!(all_lines(&g).len(), 8);
    assert_eq!(last_line(&g), "PromptButtonHoldEnded");
}

#[test]
fn nearest_visible_prompt_handles_models_and_new_obstacles() {
    let g = start(&baseplate());
    frames(&g, 60);
    lua(
        &g,
        r#"
local root = game.Players.LocalPlayer.Character.PrimaryPart
local function part(parent, x, z)
    local p = Instance.new("Part", parent)
    p.Anchored = true
    p.CanCollide = false
    p.Size = Vector3.new(1, 1, 1)
    p.Position = root.Position + Vector3.new(x, 2, z)
    return p
end
local cam = workspace.CurrentCamera
cam.CameraType = Enum.CameraType.Scriptable
cam.CFrame = CFrame.new(root.Position + Vector3.new(0, 2, 10))
local far = Instance.new("ProximityPrompt", part(workspace, 6, 0))
far.Triggered:Connect(function() print("far") end)
local m = Instance.new("Model", workspace)
m.PrimaryPart = part(m, 0, 0)
local near = Instance.new("ProximityPrompt", m)
near.Triggered:Connect(function() print("near") end)
_G.wall = part(workspace, 0, 5)
"#,
    );
    press(&g, true);
    press(&g, false);
    lua(&g, "_G.wall.Transparency = 1");
    press(&g, true);
    press(&g, false);
    assert_eq!(all_lines(&g), ["far", "near"]);
}

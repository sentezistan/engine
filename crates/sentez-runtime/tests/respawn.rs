use sentez_project::{place, templates};
use sentez_runtime::Game;

fn tick(g: &Game, seconds: f64) {
    for _ in 0..(seconds * 60.) as usize {
        g.tick(1. / 60.);
    }
}

fn run(g: &Game, src: &str) {
    g.runtime.run_source(src, "respawn probe", None).unwrap();
}

/// A tool, a resetting GUI and character scripts that connect to long-lived signals.
const SETUP: &str = r#"
local rs = game:GetService("RunService")
local function localscript(parent, source)
    local s = Instance.new("LocalScript")
    s.Source = source
    s.Parent = parent
end
local busy = [[
    local rs = game:GetService("RunService")
    rs.Heartbeat:Connect(function() local _ = script.Name end)
    game:GetService("UserInputService").InputBegan:Connect(function() local _ = script.Name end)
    while true do task.wait(0.1) end
]]
localscript(game.StarterPlayer.StarterCharacterScripts, busy)
local gui = Instance.new("ScreenGui")
gui.Name = "Hud"
gui.Parent = game.StarterGui
localscript(gui, busy)
local tool = Instance.new("Tool")
tool.Name = "Stick"
local handle = Instance.new("Part")
handle.Name = "Handle"
handle.Parent = tool
localscript(tool, busy)
tool.Parent = game.StarterPack
game.Players.RespawnTime = 0.1
game.Players.LocalPlayer:LoadCharacterAsync()
"#;

#[test]
fn fifty_respawns_leak_nothing() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    tick(&g, 0.5);
    run(&g, SETUP);
    let cycle = || {
        run(
            &g,
            r#"
            local p = game.Players.LocalPlayer
            _G.old = p.Character
            local tool = p.Backpack:FindFirstChild("Stick")
            if tool then p.Character.Humanoid:EquipTool(tool) end
            p.Character.Humanoid.Health = 0
        "#,
        );
        tick(&g, 1.);
        run(
            &g,
            r#"
            local p = game.Players.LocalPlayer
            assert(p.Character ~= _G.old and p.Character.Parent == workspace, "not respawned")
            assert(_G.old.Parent == nil, "dead character left behind")
            local huds, tools = 0, 0
            for _, c in p.PlayerGui:GetChildren() do if c.Name == "Hud" then huds += 1 end end
            for _, c in p.Backpack:GetChildren() do if c.Name == "Stick" then tools += 1 end end
            assert(huds == 1 and tools == 1, `huds {huds} tools {tools}`)
            assert(not workspace:FindFirstChild("Stick"), "dropped tool")
            _G.old = nil
        "#,
        );
    };
    for _ in 0..3 {
        cycle();
    }
    let before = g.runtime.resource_counts();
    for _ in 0..50 {
        cycle();
    }
    assert_eq!(g.runtime.resource_counts(), before);
}

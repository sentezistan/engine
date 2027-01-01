use super::*;

#[test]
fn replace_preserves_kept_objects_and_releases_previous_scene() {
    let lines = run(r#"
        local scenes = game:GetService("SceneService")
        local storage = game:GetService("ReplicatedStorage")
        local template = Instance.new("Scene", storage)
        local root = Instance.new("Model", template)
        root.Name = "Level"
        Instance.new("Folder", root).Name = "Carry"
        root:AddTag("Level")
        local binding = Component.bind("Level", function()
            print("entered")
            return function() print("left") end
        end)
        scenes.SceneLoaded:Connect(function(obj)
            assert(obj == scenes:GetActiveScene())
            assert(not pcall(function() scenes:UnloadScene() end))
            print("loaded")
        end)
        scenes.SceneUnloaded:Connect(function() print("unloaded") end)
        local first = scenes:LoadScene(template)
        local carry = first.Carry
        scenes:Keep(carry)
        assert(not pcall(function() scenes:Keep(first) end))
        local broken = Instance.new("Scene", storage)
        assert(not pcall(function() scenes:LoadScene(broken) end))
        assert(scenes:GetActiveScene() == first)
        local invalid = Instance.new("Script", Instance.new("Folder", broken))
        invalid.Source = "if true then"
        assert(not pcall(function() scenes:LoadScene(broken) end))
        assert(scenes:GetActiveScene() == first and first.Parent == workspace)
        local second = scenes:LoadScene(template)
        assert(second ~= first and second.Parent == workspace)
        scenes:UnloadScene()
        scenes:UnloadScene()
        assert(scenes:GetActiveScene() == nil and carry.Parent == workspace)
        assert(not workspace:FindFirstChild("Level"))
        binding:Disconnect()
        print("ok")
    "#);
    assert_eq!(
        lines,
        [
            "entered", "loaded", "left", "unloaded",
            "entered", "loaded", "left", "unloaded", "ok"
        ]
    );
}

#[test]
fn scene_script_connections_and_tasks_end_with_their_tree() {
    let lines = run(r#"
        local scenes = game:GetService("SceneService")
        local level = Instance.new("Scene", game:GetService("ReplicatedStorage"))
        local model = Instance.new("Folder", level)
        local code = Instance.new("Script", model)
        code.Source = [[
            workspace:GetAttributeChangedSignal("Ping"):Connect(function() print("tick") end)
            task.delay(0.1, function() print("leaked") end)
        ]]
        for i = 1, 3 do
            scenes:LoadScene(level)
            workspace:SetAttribute("Ping", i)
            scenes:UnloadScene()
        end
        workspace:SetAttribute("Ping", 4)
        print("done")
    "#);
    assert_eq!(lines, ["tick", "tick", "tick", "done"]);
}

#[test]
fn edit_mode_cannot_load_scenes() {
    let (rt, log) = rt();
    rt.set_mode(RunMode::Edit);
    rt.run_source(
        r#"
        local scenes = game:GetService("SceneService")
        local source = Instance.new("Scene")
        Instance.new("Folder", source)
        print(pcall(function() scenes:LoadScene(source) end) == false)
    "#,
        "edit",
        None,
    )
    .unwrap();
    assert_eq!(log.lines()[0].text, "true");
}

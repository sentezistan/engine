use super::*;

#[test]
fn components_follow_tag_and_tree_membership_once() {
    let lines = run(r#"
        local a = Instance.new("Folder", workspace)
        local b = Instance.new("Folder", workspace)
        a:AddTag("Switch")
        local count = 0
        local binding = Component.bind("Switch", function(object, scope)
            count += 1
            scope:Connect(workspace:GetAttributeChangedSignal("Tick"), function()
                print("tick")
            end)
            scope:OnCleanup(function() count -= 1 end)
            return function() print("leaving", count) end
        end)
        assert(count == 1)
        a.Parent = b
        a:AddTag("Switch")
        workspace:SetAttribute("Tick", 1)
        b.Parent = nil
        workspace:SetAttribute("Tick", 2)
        assert(count == 0)
        b.Parent = workspace
        a:RemoveTag("Switch")
        b:AddTag("Switch")
        a:AddTag("Switch")
        assert(count == 2)
        a:Destroy()
        binding:Disconnect()
        binding:Disconnect()
        workspace:SetAttribute("Tick", 3)
        b:RemoveTag("Switch")
        b:AddTag("Switch")
        print(count)
    "#);
    assert_eq!(
        lines,
        ["tick", "leaving 1", "leaving 1", "leaving 2", "leaving 1", "0"]
    );
}

#[test]
fn setup_can_remove_its_own_tag_and_return_cleanup() {
    let lines = run(r#"
        local item = Instance.new("Folder", workspace)
        item:AddTag("Once")
        local binding = Component.bind("Once", function(object, scope)
            scope:OnCleanup(function() print("first") end)
            object:RemoveTag("Once")
            return function() print("last") end
        end)
        binding:Disconnect()
        print("done")
    "#);
    assert_eq!(lines, ["first", "last", "done"]);
}

#[test]
fn failed_setup_releases_connections_and_does_not_block_other_objects() {
    let lines = run(r#"
        assert(not pcall(Component.bind, " ", function() end))
        local bad = Instance.new("Folder", workspace)
        local good = Instance.new("Folder", workspace)
        local binding = Component.bind("Check", function(object, scope)
            scope:Connect(workspace:GetAttributeChangedSignal("Tick"), function()
                print("event")
            end)
            if object == bad then error("setup failure") end
        end)
        bad:AddTag("Check")
        good:AddTag("Check")
        workspace:SetAttribute("Tick", 1)
        binding:Disconnect()
        print("done")
    "#);
    assert!(lines[0].contains("setup failure"), "{lines:?}");
    assert_eq!(&lines[1..], ["event", "done"]);
}

#[test]
fn destroying_the_owning_script_releases_all_bindings() {
    let (rt, log) = rt();
    let script = rt
        .data_model()
        .borrow_mut()
        .create_unchecked("Script")
        .unwrap();
    let connections = || {
        rt.resource_counts()
            .into_iter()
            .find(|(key, _)| *key == "connections")
            .unwrap()
            .1
    };
    let before = connections();
    rt.run_source(
        r#"
        local item = Instance.new("Folder", workspace)
        item:AddTag("Owner")
        Component.bind("Owner", function(object, scope)
            scope:Connect(object.Changed, function() print("leaked") end)
            return function() print("released") end
        end)
        script:Destroy()
        item.Name = "Changed"
    "#,
        "owner",
        Some(script),
    )
    .unwrap();
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["released"]);
    assert_eq!(connections(), before);
}

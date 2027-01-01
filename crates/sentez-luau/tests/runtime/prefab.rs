use super::*;

#[test]
fn detached_instances_remap_links_and_activate_only_after_parenting() {
    let lines = run(r#"
        local prefab = Instance.new("Prefab", game:GetService("ReplicatedStorage"))
        assert(not pcall(function() prefab:Instantiate() end))
        local root = Instance.new("Folder", prefab)
        local link = Instance.new("ObjectValue", root)
        link.Value = root
        root:AddTag("TemplateTest")
        local binding = Component.bind("TemplateTest", function(obj)
            assert(obj ~= root)
            print("active")
            return function() print("closed") end
        end)
        local copy = prefab:Instantiate()
        assert(copy.Parent == nil and copy.ObjectValue.Value == copy)
        copy.Parent = workspace
        copy:Destroy()
        binding:Disconnect()
        print("done")
    "#);
    assert_eq!(lines, ["active", "closed", "done"]);
}

use super::*;

#[test]
fn references_share_overrides_and_resets_follow_live_defaults() {
    let lines = run(r#"
        local schema = Instance.new("ResourceSchema", workspace)
        schema:SetAttribute("Speed", 15)
        schema:SetAttribute("Color", Color3.new(1, 0, 0))
        local source = Instance.new("CustomResource", workspace)
        source.Schema = schema
        local a = Instance.new("ObjectValue", workspace)
        local b = Instance.new("ObjectValue", workspace)
        a.Value = source
        b.Value = source
        assert(a.Value:GetField("Color") == Color3.new(1, 0, 0))
        print(a.Value:GetField("Speed"))
        a.Value:SetField("Speed", 22.5)
        schema:SetAttribute("Speed", 18)
        print(b.Value:GetField("Speed"))
        local copy = source:Clone()
        b.Value:ResetField("Speed")
        print(a.Value:GetField("Speed"), copy:GetField("Speed"))
        assert(source:GetAttribute("Speed") == nil)
        print("done")
    "#);
    assert_eq!(lines, ["15", "22.5", "18 22.5", "done"]);
}

#[test]
fn invalid_writes_and_schema_changes_do_not_corrupt_existing_values() {
    let lines = run(r#"
        local resource = Instance.new("CustomResource", workspace)
        local schema = Instance.new("ResourceSchema", workspace)
        assert(not pcall(function() resource.Schema = workspace end))
        assert(not pcall(function() resource:GetField("Active") end))
        schema:SetAttribute("Active", false)
        resource.Schema = schema
        resource:SetField("Active", true)
        assert(not pcall(function() resource:SetField("Missing", true) end))
        assert(not pcall(function() resource:SetField("Active", "bad") end))
        assert(not pcall(function() resource:SetAttribute("Active", 1) end))
        assert(not pcall(function() schema:SetAttribute("Active", 1) end))
        assert(resource:GetField("Active") == true)
        schema:SetAttribute("Active", nil)
        assert(not pcall(function() resource:GetField("Active") end))
        schema:SetAttribute("Active", "inherited")
        assert(resource:GetField("Active") == "inherited")
        schema:Destroy()
        assert(not pcall(function() resource:GetField("Active") end))
        print("safe")
    "#);
    assert_eq!(lines, ["safe"]);
}

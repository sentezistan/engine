use super::*;

#[test]
fn live_queries_share_filters_and_track_changes_inside_the_root() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local root = Instance.new("Folder", workspace)
        local first = Instance.new("Part", root)
        first.Name = "First"
        first.Anchored = true
        first:AddTag("moving")
        local nested = Instance.new("Folder", root)
        local second = Instance.new("Part", nested)
        second.Name = "Second"
        second.Anchored = true
        local h = cs:CreateCollection("BasePart.moving", root)
        assert(h.Root == root and h.Query == "BasePart.moving")
        assert(h:GetCount() == 1 and cs:GetCollections(first)[1] == h)
        assert(#root:QueryDescendants("> Part") == 1)
        assert(#root:QueryDescendants('#First, Part.moving') == 1)
        assert(not pcall(function() cs:CreateCollection("") end))
        h.OnAdded = function(item) print("in",item.Name) end
        h.OnRemoved = function(item) print("out",item.Name) end
        h.OnChanged = function(item,key) print("changed",key) end
        task.wait()
        second:AddTag("moving")
        first.Transparency = 0.5
        assert(#root:QueryDescendants("Part[Anchored=true]") == 2)
        assert(#root:QueryDescendants("Part[Anchored=false]") == 0)
        nested.Parent = nil
        task.wait()
        print(h:GetCount(), #cs:GetCollections(second))
        h:Destroy()
        assert(not pcall(function() h:GetCount() end))
        assert(#cs:GetCollections(first) == 0)
    "#);
    assert_eq!(
        lines,
        [
            "in First",
            "in Second",
            "changed Transparency",
            "out Second",
            "1 0",
            "out First"
        ]
    );
}

#[test]
fn detached_collection_follows_local_tags_attributes_and_root_destruction() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local root = Instance.new("Folder")
        local child = Instance.new("Folder", root)
        local h = cs:CreateCollection(".active[$ready]",root)
        child:AddTag("active")
        child:SetAttribute("ready",true)
        print(h:GetCount())
        child:RemoveTag("active")
        print(h:GetCount())
        root:Destroy()
        print((pcall(function() h:GetCount() end)))
    "#);
    assert_eq!(lines, ["1", "0", "false"]);
}

#[test]
fn loading_a_tagged_place_seeds_first_use_history() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(sentez_types::names::Workspace).unwrap();
    dm.add_tag(ws, "existing");
    dm.discard_pending_events();
    let log = OutputLog::default();
    let rt = LuauRuntime::new(Rc::new(RefCell::new(dm)), log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
        local cs = game:GetService("CollectionService")
        cs.TagAdded:Connect(function(tag) print(tag) end)
        workspace:RemoveTag("existing")
        workspace:AddTag("existing")
        workspace:AddTag("new")
        print(#cs:GetAllTags())
    "#,
        "loaded",
        None,
    )
    .unwrap();
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["new", "2"]);
}

#[test]
fn instance_and_service_share_tags_and_notify_only_on_changes() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local item = Instance.new("Folder", workspace)
        cs.TagAdded:Connect(function(tag) print("new", tag) end)
        cs.TagRemoved:Connect(function() print("unexpected") end)
        cs:GetInstanceAddedSignal("target"):Connect(function(obj)
            assert(obj == item and cs:HasTag(obj, "target"))
            print("added")
        end)
        cs:GetInstanceRemovedSignal("target"):Connect(function(obj)
            assert(obj == item and not obj:HasTag("target"))
            print("removed")
        end)
        cs:AddTag(item, "target")
        item:AddTag("target")
        print(table.concat(cs:GetTags(item)), table.concat(item:GetTags()))
        cs:RemoveTag(item, "target")
        item:RemoveTag("target")
        print(#cs:GetAllTags(), #cs:GetTagged("target"))
        item:AddTag("target")
        print(table.concat(cs:GetAllTags()))
    "#);
    assert_eq!(
        lines,
        [
            "new target",
            "added",
            "target target",
            "removed",
            "0 0",
            "added",
            "target"
        ]
    );
}

#[test]
fn collections_track_subtrees_across_the_game_boundary() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local a = Instance.new("Folder", workspace)
        local b = Instance.new("Folder", workspace)
        local group = Instance.new("Folder")
        local item = Instance.new("Folder", group)
        cs:GetInstanceAddedSignal("x"):Connect(function(obj)
            assert(obj == item and cs:GetTagged("x")[1] == item)
            print("in")
        end)
        cs:GetInstanceRemovedSignal("x"):Connect(function(obj)
            assert(obj == item and #cs:GetTagged("x") == 0)
            print("out")
        end)
        item:AddTag("x")
        print(#cs:GetTags(item), #cs:GetAllTags())
        group.Parent = a
        group.Parent = b
        print("moved")
        group.Parent = nil
        group.Parent = a
        group:Destroy()
        print(#cs:GetAllTags())
    "#);
    assert_eq!(lines, ["1 0", "in", "moved", "out", "in", "out", "0"]);
}

#[test]
fn numeric_ranges_and_quoted_delimiters_match_live_and_snapshot_queries() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local root = Instance.new("Folder")
        local a = Instance.new("Part", root)
        a.Name = "alpha, beta]"
        a.Transparency = 0.25
        a:SetAttribute("speed", -1)
        local query = 'Part[Name="alpha, beta]"][Transparency>=0.25][Transparency<1][$speed<=-1]'
        local h = cs:CreateCollection(query, root)
        assert(h:GetCount() == 1 and root:QueryDescendants(query)[1] == a)
        a:SetAttribute("speed", 0)
        assert(h:GetCount() == 0 and #root:QueryDescendants(query) == 0)
        a:SetAttribute("speed", -2)
        assert(h:GetCount() == 1)
        a.Transparency = 1
        assert(h:GetCount() == 0)
        assert(#root:QueryDescendants('Part[$speed>-3], #Other') == 1)
        assert(not pcall(function() root:QueryDescendants("Part[Transparency>=]") end))
        assert(not pcall(function() cs:CreateCollection("Part[$speed<bad]", root) end))
        print("ranges")
    "#);
    assert_eq!(lines, ["ranges"]);
}

#[test]
fn closed_collections_cancel_deferred_add_and_change_but_keep_final_removal() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local root = Instance.new("Folder")
        local item = Instance.new("Folder", root)
        local old = cs:CreateCollection(".tracked", root)
        old.OnAdded = function() print("stale add") end
        old.OnChanged = function() print("stale change") end
        old.OnRemoved = function() print("removed") end
        item:AddTag("tracked")
        item.Name = "First"
        assert(old:GetCount() == 1)
        old:Destroy()
        local new = cs:CreateCollection(".tracked", root)
        new.OnAdded = function() print("new") end
        new.OnChanged = function(_, key) print(key) end
        task.wait()
        item.Name = "Second"
        task.wait()
        assert(#cs:GetCollections(item) == 1)
    "#);
    assert_eq!(lines, ["removed", "new", "Name"]);
}

#[test]
fn destroying_the_query_root_invalidates_queued_callbacks() {
    let lines = run(r#"
        local cs = game:GetService("CollectionService")
        local root = Instance.new("Folder")
        local item = Instance.new("Folder", root)
        local h = cs:CreateCollection('#Visible', root)
        h.OnAdded = function() print("stale") end
        item.Name = "Visible"
        assert(h:GetCount() == 1)
        root:Destroy()
        task.wait()
        print((pcall(function() h:GetCount() end)))
    "#);
    assert_eq!(lines, ["false"]);
}

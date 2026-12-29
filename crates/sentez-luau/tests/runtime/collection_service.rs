use super::*;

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

use super::*;
use sentez_types::{names as n, EnumValue, Variant};

fn with_behavior(behavior: &str) -> (LuauRuntime, OutputLog) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(n::Workspace).unwrap();
    let value = dm
        .db()
        .enum_info(n::SignalBehavior)
        .unwrap()
        .by_name(behavior)
        .unwrap()
        .value;
    dm.set_property(
        ws,
        n::SignalBehavior,
        Variant::Enum(EnumValue::new(n::SignalBehavior, value)),
    )
    .unwrap();
    let log = OutputLog::default();
    let runtime = LuauRuntime::new(Rc::new(RefCell::new(dm)), log.clone(), RunMode::Play).unwrap();
    (runtime, log)
}

fn output(log: &OutputLog) -> Vec<String> {
    log.lines().into_iter().map(|line| line.text).collect()
}

#[test]
fn parent_signals_follow_the_place_policy() {
    for behavior in ["Default", "Immediate", "AncestryDeferred", "Deferred"] {
        let (rt, log) = with_behavior(behavior);
        rt.run_source(
            r#"
            local parent = Instance.new("Folder")
            local child = Instance.new("Folder")
            parent.ChildAdded:Connect(function(c) assert(c == child) print("added") end)
            child.Changed:Connect(function(key) print(key) end)
            child:GetPropertyChangedSignal("Parent"):Connect(function() print("property") end)
            child.Parent = parent
            child.Name = "renamed"
            print("done")
        "#,
            "parent",
            None,
        )
        .unwrap();
        let expected = match behavior {
            "AncestryDeferred" => vec!["Name", "done", "added", "Parent", "property"],
            "Deferred" => vec!["done", "added", "Parent", "property", "Name"],
            _ => vec!["added", "Parent", "property", "Name", "done"],
        };
        let before = expected.iter().position(|s| *s == "done").unwrap() + 1;
        assert_eq!(output(&log), &expected[..before], "{behavior}");
        rt.step(1.0 / 60.0);
        assert_eq!(output(&log), expected, "{behavior}");
    }
}

#[test]
fn deferred_once_disconnect_and_owner_cleanup() {
    let (rt, log) = with_behavior("Deferred");
    rt.run_source(
        r#"
        local event = Instance.new("BindableEvent")
        local c = event.Event:Connect(function() print("cancelled") end)
        event.Event:Once(function(v) print(v) end)
        event.Destroying:Connect(function() print("destroy") end)
        event:Fire("first")
        event:Fire("second")
        c:Disconnect()
        event:Destroy()
        print("done")
    "#,
        "queue",
        None,
    )
    .unwrap();
    assert_eq!(output(&log), ["done"]);
    rt.step(1.0 / 60.0);
    assert_eq!(output(&log), ["done", "first", "destroy"]);
}

#[test]
fn shutdown_discards_pending_callbacks() {
    let (rt, log) = with_behavior("Deferred");
    rt.run_source(
        r#"
        workspace.ChildAdded:Connect(function() print("late") end)
        Instance.new("Folder", workspace)
        print("queued")
    "#,
        "stop",
        None,
    )
    .unwrap();
    rt.shutdown();
    rt.step(1.0 / 60.0);
    assert_eq!(output(&log), ["queued"]);
}

#[test]
fn frame_phases_are_ordered_and_render_is_client_only() {
    for mode in [RunMode::Play, RunMode::Server] {
        let (rt, log) = rt();
        rt.set_mode(mode);
        rt.run_source(r#"
            local rs = game:GetService("RunService")
            for _, phase in {"PreAnimation", "Stepped", "PreSimulation", "PostSimulation", "Heartbeat", "RenderStepped", "PreRender"} do
                rs[phase]:Once(function() print(phase) end)
            end
        "#, "phases", None).unwrap();
        rt.step(1.0 / 60.0);
        let mut expected = vec![
            "PreAnimation",
            "Stepped",
            "PreSimulation",
            "PostSimulation",
            "Heartbeat",
        ];
        if mode == RunMode::Play {
            expected.extend(["RenderStepped", "PreRender"]);
        }
        assert_eq!(output(&log), expected);
    }
}

//! `task.cancel`, destroyed scripts and disconnected signal handlers.
use super::*;

#[test]
fn cancel_stops_a_thread_waiting_on_a_signal() {
    let out = run(r#"
        local event = Instance.new("BindableEvent")
        local thread = task.spawn(function()
            event.Event:Wait()
            print("resumed")
        end)
        task.cancel(thread)
        event:Fire()
        print(coroutine.status(thread))
    "#);
    assert_eq!(out, ["dead"]);
}

#[test]
fn cancel_stops_a_thread_due_in_the_same_frame() {
    let out = run(r#"
        local second
        task.delay(0.1, function() task.cancel(second) end)
        second = task.delay(0.1, function() print("cancelled thread ran") end)
        local third
        task.spawn(function()
            task.wait(0.2)
            task.cancel(third)
        end)
        third = task.spawn(function()
            task.wait(0.2)
            print("cancelled wait ran")
        end)
    "#);
    assert_eq!(out, Vec::<String>::new());
}

#[test]
fn destroying_a_script_stops_its_threads_due_in_the_same_frame() {
    let (rt, log) = rt();
    let [first, second] = ["First", "Second"].map(|name| {
        let mut dm = rt.data_model().borrow_mut();
        let id = dm.create_unchecked("Script").unwrap();
        dm.set_property(id, "Name", sentez_types::Variant::String(name.into()))
            .unwrap();
        let workspace = dm.find_service("Workspace").unwrap();
        dm.set_parent(id, Some(workspace)).unwrap();
        id
    });
    rt.run_source(
        "task.wait(0.1) workspace.Second:Destroy()",
        "a",
        Some(first),
    )
    .unwrap();
    rt.run_source(
        "task.wait(0.1) print('destroyed script ran')",
        "b",
        Some(second),
    )
    .unwrap();
    rt.step(0.2);
    assert!(
        log.lines().is_empty(),
        "{:?}",
        log.lines().first().map(|l| &l.text)
    );
}

#[test]
fn a_handler_disconnected_during_the_event_does_not_run() {
    let out = run(r#"
        local event = Instance.new("BindableEvent")
        local second, once
        event.Event:Connect(function()
            print("first")
            second:Disconnect()
            once:Disconnect()
        end)
        second = event.Event:Connect(function() print("second") end)
        once = event.Event:Once(function() print("once") end)
        event:Fire()
    "#);
    assert_eq!(out, ["first"]);
}

#[test]
fn once_still_fires_exactly_once_when_the_event_is_refired_by_a_handler() {
    let out = run(r#"
        local event = Instance.new("BindableEvent")
        local depth = 0
        event.Event:Connect(function()
            depth += 1
            if depth == 1 then event:Fire() end
        end)
        event.Event:Once(function() print("once") end)
        event:Fire()
        event:Fire()
    "#);
    assert_eq!(out, ["once"]);
}

#[test]
fn render_bindings_and_their_waits_end_with_the_script() {
    let (rt, log) = rt();
    let owner = rt
        .data_model()
        .borrow_mut()
        .create_unchecked(sentez_types::names::Script)
        .unwrap();
    rt.run_source(
        r#"
        local rs = game:GetService("RunService")
        rs:BindToRenderStep("camera", 1, function()
            print("started")
            task.wait()
            print("resumed")
        end)
        rs:BindToRenderStep("camera", 2, function() script:Destroy() end)
        rs:BindToRenderStep("camera", 3, function() print("late") end)
    "#,
        "bindings",
        Some(owner),
    )
    .unwrap();
    for _ in 0..2 {
        rt.step(1.0 / 60.0);
    }
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["started"]);
    assert!(rt.resource_counts().contains(&("render_steps", 0)));
}

#[test]
fn debris_outlives_the_script_that_queued_it() {
    let (runtime, log) = rt();
    let dm = runtime.data_model().clone();
    let script = dm.borrow_mut().create_unchecked("Script").unwrap();
    let workspace = dm.borrow_mut().get_service("Workspace").unwrap();
    dm.borrow_mut().set_parent(script, Some(workspace)).unwrap();
    runtime
        .run_source(
            r#"
            local part = Instance.new("Part", workspace)
            part.Name = "Bullet"
            game:GetService("Debris"):AddItem(part, 0.1)
            script:Destroy()
            "#,
            "shot",
            Some(script),
        )
        .unwrap();
    for _ in 0..30 {
        runtime.step(1.0 / 60.0);
    }
    let left = dm.borrow().find_first_child(workspace, "Bullet", false);
    assert_eq!(left, None, "{:?}", log.lines());
}

#[test]
fn unbinding_skips_pending_calls_and_rebinding_waits_one_frame() {
    let out = run(r#"
        local rs = game:GetService("RunService")
        local frame = 0
        rs:BindToRenderStep("old", 5, function() print("stale") end)
        rs:BindToRenderStep("old", 5, function() print("duplicate") end)
        rs:BindToRenderStep("first", 5, function()
            frame += 1
            if frame == 1 then
                rs:UnbindFromRenderStep("old")
                rs:BindToRenderStep("old", 5, function()
                    print("new", frame)
                    rs:UnbindFromRenderStep("old")
                end)
            end
        end)
        rs:BindToRenderStep("last", 8, function()
            print("last", frame)
            rs:UnbindFromRenderStep("last")
        end)
    "#);
    assert_eq!(out, ["last 1", "new 2"]);
}

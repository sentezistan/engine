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

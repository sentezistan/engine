use super::*;
use sentez_dom::input_actions::ActionMap;

fn game() -> (LuauRuntime, OutputLog) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut map = ActionMap::default();
    for button in ["E", "MouseButton1", "ButtonA"] {
        map.bind("Play", button, "Use").unwrap();
    }
    map.bind("Menu", "E", "Accept").unwrap();
    map.write(&mut dm).unwrap();
    let log = OutputLog::default();
    let rt = LuauRuntime::new(Rc::new(RefCell::new(dm)), log.clone(), RunMode::Play).unwrap();
    rt.run_scripts();
    log.clear();
    rt.run_source(
        r#"
        local a = game:GetService("ContextActionService")
        assert(a:GetInputContext() == "Play")
        assert(#a:GetActionInputs("Play", "Use") == 3)
        a.ActionChanged:Connect(function(name, down, context)
            print(context .. "/" .. name .. "/" .. tostring(down))
        end)
        "#,
        "setup",
        None,
    ).unwrap();
    (rt, log)
}

fn lines(log: &OutputLog) -> Vec<String> {
    log.lines().into_iter().map(|line| line.text).collect()
}

#[test]
fn multiple_buttons_share_edges_and_context_changes_release_once() {
    let (rt, log) = game();
    let send = |kind, key, phase| rt.input(kind, key, phase, 0., 0., 0.).unwrap();
    send("Keyboard", "E", "Begin");
    send("Keyboard", "E", "Begin");
    send("MouseButton1", "None", "Begin");
    send("MouseButton1", "None", "End");
    assert_eq!(lines(&log), ["Play/Use/true"]);
    rt.run_source(
        r#"
        local a = game:GetService("ContextActionService")
        assert(a:IsActionDown("Use"))
        assert(not pcall(function() a:SetInputContext("missing") end))
        a:SetInputContext("Menu")
        assert(not a:IsActionDown("Use"))
        "#,
        "menu",
        None,
    ).unwrap();
    send("Keyboard", "E", "Begin");
    send("Keyboard", "E", "End");
    send("Keyboard", "E", "Begin");
    send("Blur", "", "End");
    assert_eq!(lines(&log), [
        "Play/Use/true", "Play/Use/false", "Menu/Accept/true", "Menu/Accept/false"
    ]);
}

#[test]
fn controller_rebind_and_input_priority_are_session_local() {
    let (rt, log) = game();
    rt.gamepad_connection(true);
    rt.input("Gamepad1", "ButtonA", "Begin", 0., 0., 0.).unwrap();
    rt.run_source(
        r#"
        local u = game:GetService("UserInputService")
        local a = game:GetService("ContextActionService")
        local pad = Enum.UserInputType.Gamepad1
        assert(u.GamepadEnabled and u:GetGamepadConnected(pad))
        assert(u:GetConnectedGamepads()[1] == pad)
        assert(u:IsGamepadButtonDown(pad, Enum.KeyCode.ButtonA))
        a:SetInputBinding("Play", "ButtonA", "Other")
        assert(not a:IsActionDown("Other") and not a:IsActionDown("Use"))
        a:BindAction("block", function() return Enum.ContextActionResult.Sink end, false, Enum.KeyCode.E)
        "#,
        "change",
        None,
    ).unwrap();
    rt.input("Gamepad1", "ButtonA", "End", 0., 0., 0.).unwrap();
    rt.input("Keyboard", "E", "Begin", 0., 0., 0.).unwrap();
    rt.input("Gamepad1", "ButtonA", "Begin", 0., 0., 0.).unwrap();
    rt.run_source(
        r#"game:GetService("ContextActionService"):RemoveInputBinding("Play", "ButtonA")"#,
        "remove",
        None,
    ).unwrap();
    assert_eq!(lines(&log), [
        "Play/Use/true", "Play/Use/false", "Play/Other/true", "Play/Other/false"
    ]);
    let dm = rt.data_model().borrow();
    assert_eq!(ActionMap::read(&dm).unwrap().action("Play", "ButtonA"), Some("Use"));
}

//! End-to-end: real Luau scripts against a real DataModel.

use sentez_dom::DataModel;
use sentez_luau::{LogKind, LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;
mod brick_color;
mod camera_input;
mod class_contract;
mod collection_service;
mod component;
mod custom_resource;
mod file_system_service;
mod input_actions;
mod language;
mod physics;
mod player;
mod prefab;
mod scene_service;
mod scheduling;
mod signals;
mod teams;

fn rt() -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    (
        LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap(),
        log,
    )
}

#[test]
fn play_reports_the_side_of_each_script() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    let runtime = LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).unwrap();
    for class in ["Script", "LocalScript"] {
        let id = dm.borrow_mut().create_unchecked(class).unwrap();
        runtime
            .run_source(
                "local r=game:GetService('RunService') print(r:IsServer(),r:IsClient())",
                "side",
                Some(id),
            )
            .unwrap();
    }
    let lines: Vec<_> = log.lines().into_iter().map(|x| x.text).collect();
    assert_eq!(lines, ["true false", "false true"]);
}

fn run(src: &str) -> Vec<String> {
    let (rt, log) = rt();
    rt.run_source(src, "test", None).ok();
    for _ in 0..120 {
        rt.step(1.0 / 60.0);
    }
    log.lines().into_iter().map(|l| l.text).collect()
}

#[test]
fn run_service_reports_initial_physics_and_test_state() {
    let (runtime, _) = rt();
    runtime
        .run_source(
            r#"
        local service = game:GetService("RunService")
        assert(service:GetPhysicsStepId() == 0)
        assert(service:IsTeamTest() == false)
        assert(service:IsResimulating() == false)
    "#,
            "physics_state",
            None,
        )
        .unwrap();
}

#[test]
fn studio_host_is_independent_of_run_mode() {
    let (runtime, _) = rt();
    for (mode, studio, run, edit) in [
        (RunMode::Play, false, false, false),
        (RunMode::Play, true, false, false),
        (RunMode::Server, true, true, false),
        (RunMode::Edit, true, false, true),
    ] {
        runtime.set_mode(mode);
        runtime.set_studio(studio);
        runtime.run_source(&format!("local r=game:GetService('RunService') assert(r:IsStudio()=={studio}) assert(r:IsRunMode()=={run}) assert(r:IsEdit()=={edit}) assert(r:IsRunning()~={edit})"),"mode",None).unwrap();
    }
}

#[test]
fn play_focus_tracks_the_runtime_textbox() {
    let (rt, _) = rt();
    let id = rt
        .data_model()
        .borrow_mut()
        .create(sentez_types::names::TextBox)
        .unwrap();
    rt.text_box_focus(id, true, false);
    rt.run_source(
        "assert(game:GetService('UserInputService'):GetFocusedTextBox().ClassName == 'TextBox')",
        "focus",
        None,
    )
    .unwrap();
    rt.text_box_focus(id, false, true);
    rt.run_source(
        "assert(game:GetService('UserInputService'):GetFocusedTextBox() == nil)",
        "blur",
        None,
    )
    .unwrap();
}

#[test]
fn frame_signals_keep_their_argument_counts() {
    let (runtime, log) = rt();
    runtime
        .run_source(
            r##"
            local rs = game:GetService("RunService")
            rs.Stepped:Connect(function(...) print(select("#", ...)) end)
            rs.Heartbeat:Connect(function(...) print(select("#", ...)) end)
            "##,
            "frame_args",
            None,
        )
        .unwrap();
    runtime.step(1.0 / 60.0);
    let counts: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(counts, ["2", "1"]);
}

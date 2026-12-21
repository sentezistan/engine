//! Start reports (A18) and host-bridge failures (A21) as Output shows them.

use sentez_dom::DataModel;
use sentez_luau::{Bridge, FailureStage, LogKind, LuauRuntime, OutputLog, RunMode};
use sentez_types::Variant;
use std::cell::RefCell;
use std::rc::Rc;

fn place_with(scripts: &[(&str, &str, bool)]) -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    {
        let mut dm = dm.borrow_mut();
        let sss = dm.get_service("ServerScriptService").unwrap();
        for (name, source, disabled) in scripts {
            let id = dm.create("Script").unwrap();
            dm.set_property(id, "Name", Variant::String((*name).into()))
                .unwrap();
            dm.set_property(id, "Source", Variant::String((*source).into()))
                .unwrap();
            dm.set_property(id, "Disabled", Variant::Bool(*disabled))
                .unwrap();
            dm.set_parent(id, Some(sss)).unwrap();
        }
    }
    let log = OutputLog::default();
    (
        LuauRuntime::new(dm, log.clone(), RunMode::Server).unwrap(),
        log,
    )
}

fn texts(log: &OutputLog) -> Vec<String> {
    log.lines().into_iter().map(|l| l.text).collect()
}

#[test]
fn start_counts_are_separate_and_name_the_failures() {
    let (rt, log) = place_with(&[
        ("Good", "print('good')", false),
        ("Waits", "task.wait(1) error('late')", false),
        ("Syntax", "local = = 1", false),
        ("Runtime", "error('boom')", false),
        ("Off", "print('never')", true),
    ]);
    let report = rt.run_scripts();
    assert_eq!(report.candidates, 4);
    assert_eq!(report.started, 3);
    assert_eq!(report.succeeded, 2);
    assert_eq!(report.failed.len(), 2);
    let stage = |name: &str| {
        report
            .failed
            .iter()
            .find(|f| f.name.ends_with(name))
            .map(|f| f.stage)
    };
    assert_eq!(stage("Syntax"), Some(FailureStage::Compile));
    assert_eq!(stage("Runtime"), Some(FailureStage::Run));
    assert!(report
        .failed
        .iter()
        .any(|f| f.name.ends_with("Runtime") && f.message.contains("boom")));
    assert!(texts(&log).iter().any(|t| t == "good"));
    assert!(!texts(&log).iter().any(|t| t == "never"));

    let lines = rt.report_lines(&report);
    assert_eq!(lines[0].0, LogKind::Warning);
    assert!(lines[0].1.contains("4 found") && lines[0].1.contains("3 started"));
    assert!(lines[0].1.contains("2 ran without error") && lines[0].1.contains("2 failed"));
    assert!(lines[1].1.contains("Syntax") && lines[1].1.contains("Runtime"));
    assert!(!lines[1].1.contains("Good"));
}

#[test]
fn an_all_good_start_is_reported_as_info_without_a_failure_line() {
    let (rt, _log) = place_with(&[("Good", "local x = 1", false)]);
    let report = rt.run_scripts();
    assert_eq!(
        (report.candidates, report.started, report.succeeded),
        (1, 1, 1)
    );
    let lines = rt.report_lines(&report);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].0, LogKind::Info);
}

#[test]
fn an_empty_start_reports_zero_everywhere() {
    let (rt, _log) = place_with(&[]);
    let report = rt.run_scripts();
    assert_eq!(report, Default::default());
    assert!(rt.report_lines(&report)[0].1.contains("0 found"));
}

#[test]
fn a_failing_input_bridge_reaches_output_with_context_and_does_not_spam() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        "game:GetService('ContextActionService'):BindAction('Boom', function() error('handler boom') end, false, Enum.KeyCode.W)",
        "Binder",
        None,
    )
    .unwrap();
    rt.run_scripts();
    let before = texts(&log).len();
    let failures = (0..50)
        .filter(|_| rt.input("Keyboard", "W", "Begin", 0., 0., 0.).is_err())
        .count();
    let lines = texts(&log)[before..].to_vec();
    assert!(
        failures > 0,
        "the bound handler must surface through input()"
    );
    assert_eq!(lines.len(), 1, "{lines:?}");
    assert!(lines[0].contains("Input bridge") && lines[0].contains("Keyboard W Begin"));
    assert!(lines[0].contains("handler boom"));
    assert_eq!(log.lines().last().unwrap().kind, LogKind::Error);
}

#[test]
fn a_bridge_failure_repeats_with_its_count_after_the_configured_interval() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Edit).unwrap();
    let error = mlua::Error::runtime("same");
    for _ in 0..1000 {
        rt.report_bridge_error(Bridge::Events, "ChildAdded", &error);
    }
    let lines = texts(&log);
    assert!(lines.len() > 1 && lines.len() < 10, "{lines:?}");
    assert!(lines[0].contains("DOM event bridge") && lines[0].contains("ChildAdded"));
    assert!(lines[1].contains("times so far"));
}

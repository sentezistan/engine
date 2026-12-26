use super::*;

#[test]
pub(super) fn a_runaway_script_ends_play_and_the_next_play_is_clean() {
    let mut s = EditorSession::new();
    let script = script_with(&mut s, "_G.leak = 1 while true do end");
    let before = s.dm.borrow().len();
    s.play();
    assert!(!s.is_playing());
    assert!(has_line(&s, "Script timeout"));
    assert!(has_line(
        &s,
        "Play stopped: a script exceeded the execution time limit"
    ));
    assert_eq!(before, s.dm.borrow().len());
    s.set_property(
        script,
        "Source",
        Variant::String("print('fresh', _G.leak == nil)".into()),
    );
    s.play();
    s.tick(1. / 60.);
    assert!(s.is_playing());
    assert!(has_line(&s, "fresh true"));
    s.stop();
}

#[test]
pub(super) fn play_reports_started_ok_and_failed_scripts_apart() {
    let mut s = EditorSession::new();
    script_with(&mut s, "print('fine')");
    script_with(&mut s, "error('broken start')");
    script_with(&mut s, "local = = 1");
    s.play();
    let summary = s
        .log
        .lines()
        .into_iter()
        .find(|l| l.text.starts_with("Scripts:"))
        .expect("start summary")
        .text;
    assert!(summary.contains("3 found") && summary.contains("2 started"));
    assert!(summary.contains("1 ran without error") && summary.contains("2 failed"));
    assert!(has_line(&s, "Scripts with errors:"));
    assert!(has_line(&s, "broken start"));
    s.stop();
}

#[test]
pub(super) fn a_runaway_frame_handler_ends_play_from_tick() {
    let mut s = EditorSession::new();
    script_with(
        &mut s,
        "game:GetService('RunService').Heartbeat:Connect(function() while true do end end)",
    );
    s.play();
    assert!(s.is_playing());
    s.tick(1. / 60.);
    assert!(!s.is_playing());
    assert!(has_line(
        &s,
        "Play stopped: a script exceeded the execution time limit"
    ));
}

#[test]
pub(super) fn a_memory_error_swallowed_by_pcall_still_ends_play() {
    let mut s = EditorSession::new();
    let shipped = sentez_luau::Budget::configured().unwrap();
    s.play_budget = Some(sentez_luau::Budget {
        memory_limit_mib: 24,
        time_limit_ms: shipped.time_limit_ms * 120,
        ..shipped
    });
    script_with(
        &mut s,
        "pcall(function() local t = {} while true do t[#t + 1] = {1, 2, 3, 4} end end)",
    );
    s.play();
    assert!(!s.is_playing());
    assert!(has_line(
        &s,
        "Play stopped: the script VM exceeded its memory limit"
    ));
}

#[test]
pub(super) fn a_vm_cut_by_input_is_not_stepped_again_before_play_ends() {
    let mut s = EditorSession::new();
    script_with(
            &mut s,
            "local n = 0\n\
             game:GetService('RunService').Heartbeat:Connect(function() n += 1 print('beat', n) end)\n\
             game:GetService('UserInputService').InputBegan:Connect(function() while true do end end)",
        );
    s.play();
    s.tick(1. / 60.);
    let beats = |s: &EditorSession| {
        s.log
            .lines()
            .iter()
            .filter(|l| l.text.starts_with("beat"))
            .count()
    };
    assert_eq!(beats(&s), 1);
    let runtime = &s.play.as_ref().unwrap().runtime;
    runtime.input("Keyboard", "A", "Begin", 0., 0., 0.).unwrap();
    s.tick(1. / 60.);
    assert!(!s.is_playing());
    assert_eq!(beats(&s), 1, "the cut VM ran another frame");
}

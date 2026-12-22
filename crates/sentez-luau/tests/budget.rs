//! The execution budget: runaway scripts are cut, the VM stays usable, and a new VM starts clean.

use sentez_dom::DataModel;
use sentez_luau::{AbortKind, Budget, LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const SLOW_TEST_CEILING: Duration = Duration::from_secs(20);

fn runtime(budget: &Budget) -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    let rt = LuauRuntime::with_budget(dm, log.clone(), RunMode::Play, budget.clone()).unwrap();
    (rt, log)
}

fn tight_time() -> Budget {
    Budget {
        time_limit_ms: 50,
        ..Budget::configured().unwrap()
    }
}

fn texts(log: &OutputLog) -> Vec<String> {
    log.lines().into_iter().map(|l| l.text).collect()
}

fn timed(f: impl FnOnce()) -> Duration {
    let start = Instant::now();
    f();
    start.elapsed()
}

#[test]
fn an_infinite_loop_is_cut_and_reported() {
    let (rt, log) = runtime(&tight_time());
    let took = timed(|| {
        rt.run_source("while true do end", "Loop", None).ok();
    });
    assert!(took < SLOW_TEST_CEILING, "took {took:?}");
    assert!(texts(&log).iter().any(|t| t.contains("Script timeout")));
    let abort = rt.take_abort().expect("time abort recorded");
    assert_eq!(abort.kind, AbortKind::Time);
    assert!(abort.message.contains("50 ms"));
    assert!(rt.take_abort().is_none());
}

#[test]
fn a_script_cannot_swallow_the_cut_with_pcall() {
    let (rt, log) = runtime(&tight_time());
    let took = timed(|| {
        rt.run_source(
            "while true do pcall(function() while true do end end) end",
            "Swallow",
            None,
        )
        .ok();
    });
    assert!(took < SLOW_TEST_CEILING, "took {took:?}");
    assert!(texts(&log).iter().any(|t| t.contains("Script timeout")));
}

#[test]
fn loops_started_from_the_scheduler_and_signals_are_cut() {
    let (rt, log) = runtime(&tight_time());
    rt.run_source(
        r#"
        task.spawn(function() task.wait() while true do end end)
        game:GetService("RunService").Heartbeat:Connect(function() while true do end end)
        "#,
        "Late",
        None,
    )
    .unwrap();
    let took = timed(|| {
        for _ in 0..3 {
            rt.step(1.0 / 60.0);
        }
    });
    assert!(took < SLOW_TEST_CEILING, "took {took:?}");
    let timeouts = texts(&log)
        .iter()
        .filter(|t| t.contains("Script timeout"))
        .count();
    assert!(timeouts >= 1);
}

#[test]
fn the_budget_is_per_entry_so_a_later_frame_runs() {
    let (rt, log) = runtime(&tight_time());
    rt.run_source("while true do end", "Loop", None).ok();
    rt.take_abort();
    rt.run_source("print('after')", "After", None).unwrap();
    assert!(texts(&log).iter().any(|t| t == "after"));
}

#[test]
fn memory_growth_stops_at_the_limit_and_the_vm_survives() {
    let budget = Budget {
        memory_limit_mib: 24,
        time_limit_ms: 60_000,
        ..Budget::configured().unwrap()
    };
    let (rt, log) = runtime(&budget);
    assert!(rt.used_memory() < budget.memory_bytes());
    rt.run_source(
        "local t = {} while true do t[#t + 1] = {1, 2, 3, 4} end",
        "Grow",
        None,
    )
    .ok();
    let peak = rt.used_memory();
    assert!(
        texts(&log)
            .iter()
            .any(|t| t.to_lowercase().contains("not enough memory")),
        "{:?}",
        texts(&log)
    );
    assert!(peak <= budget.memory_bytes(), "peak {peak}");
    assert_eq!(rt.take_abort().unwrap().kind, AbortKind::Memory);
    rt.run_source(
        "collectgarbage() print('alive', #game:GetChildren() > 0)",
        "Alive",
        None,
    )
    .unwrap();
    assert!(texts(&log).iter().any(|t| t == "alive true"));
    assert!(rt.used_memory() < budget.memory_bytes() / 2);
}

fn small_memory() -> Budget {
    Budget {
        memory_limit_mib: 24,
        time_limit_ms: 60_000,
        ..Budget::configured().unwrap()
    }
}

#[test]
fn a_script_cannot_swallow_the_memory_cut_with_pcall() {
    for call in [
        "pcall(grow)",
        "xpcall(grow, function(e) return e end)",
        "coroutine.wrap(function() pcall(grow) end)()",
    ] {
        let (rt, log) = runtime(&small_memory());
        rt.run_source(
            &format!(
                "local function grow() local t = {{}} while true do t[#t + 1] = {{1, 2, 3, 4}} end end\n\
                 {call}\nprint('went on')"
            ),
            "Swallow",
            None,
        )
        .ok();
        assert!(
            texts(&log).iter().any(|t| t == "went on"),
            "{call}: {:?}",
            texts(&log)
        );
        assert_eq!(
            rt.take_abort().map(|a| a.kind),
            Some(AbortKind::Memory),
            "{call}"
        );
    }
}

#[test]
fn ordinary_pcall_failures_are_not_aborts() {
    let (rt, log) = runtime(&small_memory());
    rt.run_source(
        "print(pcall(error, 'not enough time')) print(pcall(error, {}))",
        "Plain",
        None,
    )
    .unwrap();
    assert!(rt.take_abort().is_none(), "{:?}", texts(&log));
}

#[test]
fn string_doubling_is_bounded_by_the_memory_limit() {
    let budget = Budget {
        memory_limit_mib: 24,
        time_limit_ms: 60_000,
        ..Budget::configured().unwrap()
    };
    let (rt, log) = runtime(&budget);
    rt.run_source("local s = 'x' while true do s = s .. s end", "Double", None)
        .ok();
    assert!(
        texts(&log)
            .iter()
            .any(|t| t.to_lowercase().contains("not enough memory")),
        "{:?}",
        texts(&log)
    );
    assert!(rt.used_memory() <= budget.memory_bytes());
}

#[test]
fn a_new_vm_after_a_cut_is_clean() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let first_log = OutputLog::default();
    let first =
        LuauRuntime::with_budget(dm.clone(), first_log, RunMode::Play, tight_time()).unwrap();
    first
        .run_source("_G.leak = 'stale' while true do end", "Dirty", None)
        .ok();
    assert!(first.take_abort().is_some());
    first.shutdown();
    drop(first);

    let log = OutputLog::default();
    let second = LuauRuntime::with_budget(dm, log.clone(), RunMode::Play, tight_time()).unwrap();
    assert!(second.take_abort().is_none());
    second
        .run_source("print(_G.leak == nil, task.wait == nil)", "Fresh", None)
        .unwrap();
    second.step(1.0 / 60.0);
    assert!(texts(&log).iter().any(|t| t == "true false"));
    assert!((second.time() - 1.0 / 60.0).abs() < 1e-9);
}

#[test]
fn the_shipped_budget_lets_ordinary_scripts_finish() {
    let (rt, log) = runtime(&Budget::configured().unwrap());
    rt.run_source(
        "local n = 0 for i = 1, 200000 do n += i end print(n)",
        "Work",
        None,
    )
    .unwrap();
    assert!(rt.take_abort().is_none());
    assert!(texts(&log).iter().any(|t| t == "20000100000"));
}

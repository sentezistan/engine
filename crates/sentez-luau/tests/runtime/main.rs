//! End-to-end: real Luau scripts against a real DataModel.

use sentez_dom::DataModel;
use sentez_luau::{LogKind, LuauRuntime, OutputLog, RunMode};
use std::cell::RefCell;
use std::rc::Rc;
mod camera_input;
mod language;
mod physics;
mod player;

fn rt() -> (LuauRuntime, OutputLog) {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    let log = OutputLog::default();
    (
        LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap(),
        log,
    )
}

fn run(src: &str) -> Vec<String> {
    let (rt, log) = rt();
    rt.run_source(src, "test", None).ok();
    for _ in 0..120 {
        rt.step(1.0 / 60.0);
    }
    log.lines().into_iter().map(|l| l.text).collect()
}

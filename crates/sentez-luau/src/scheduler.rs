//! Cooperative scheduler behind the `task` library.
//!
//! Scripts run as Lua coroutines. A coroutine that calls `task.wait(n)` yields
//! `("wait", n)` (see `luau/prelude.luau`); `resume` interprets that and parks the thread here.

use crate::shared::Shared;
use mlua::{IntoLuaMulti, Lua, MultiValue, Thread, ThreadStatus, Value};
use sentez_types::InstanceId;
use std::cell::Cell;
use std::rc::Rc;

pub enum Wake {
    /// Resumed with the elapsed seconds (return value of `task.wait`).
    Wait { started: f64 },
    /// Resumed with fixed arguments (`task.delay`, `task.defer`).
    Call(MultiValue),
    /// Explicit Disconnect cancels queued calls, even after Once left the hub.
    Signal {
        args: MultiValue,
        live: Rc<Cell<bool>>,
    },
}

pub struct Scheduled {
    pub thread: Thread,
    pub at: f64,
    pub wake: Wake,
    pub script: Option<InstanceId>,
}

#[derive(Default)]
pub struct Scheduler {
    queue: Vec<Scheduled>,
    next: Option<f64>,
}

impl Scheduler {
    /// Threads waiting to be resumed.
    pub fn len(&self) -> usize {
        self.queue.len()
    }
    pub fn push(&mut self, item: Scheduled) {
        self.next = Some(self.next.map_or(item.at, |n| n.min(item.at)));
        self.queue.push(item);
    }
    pub fn cancel(&mut self, thread: &Thread) {
        self.queue.retain(|s| &s.thread != thread);
    }
    /// Drops the waits of destroyed scripts.
    pub fn forget_scripts(&mut self, scripts: &std::collections::HashSet<InstanceId>) {
        self.queue
            .retain(|s| !s.script.is_some_and(|i| scripts.contains(&i)));
    }
    pub fn clear(&mut self) {
        self.queue.clear();
        self.next = None;
    }
    fn take_due(&mut self, now: f64) -> Vec<Scheduled> {
        if self.next.is_none_or(|d| now < d) {
            return Vec::new();
        }
        let mut due: Vec<_> = self.queue.extract_if(.., |s| s.at <= now).collect();
        self.next = self.queue.iter().map(|s| s.at).reduce(f64::min);
        due.sort_by(|a, b| a.at.total_cmp(&b.at));
        due
    }
}

/// Resumes `thread` and routes whatever it yielded. Errors go to the Output log.
pub fn resume(lua: &Lua, shared: &Rc<Shared>, thread: Thread, args: impl IntoLuaMulti) {
    let _ = resume_checked(lua, shared, thread, args);
}

/// Like `resume`, and returns the message of the error it already logged.
pub fn resume_checked(
    lua: &Lua,
    shared: &Rc<Shared>,
    thread: Thread,
    args: impl IntoLuaMulti,
) -> Result<(), String> {
    match thread.resume::<MultiValue>(args) {
        Ok(yielded) => {
            if thread.status() != ThreadStatus::Resumable {
                return Ok(());
            }
            let mut it = yielded.into_iter();
            let now = shared.time.get();
            match it.next() {
                Some(Value::String(s)) if s.to_str().map(|s| &*s == "wait").unwrap_or(false) => {
                    let secs = match it.next() {
                        Some(Value::Number(n)) => n.max(0.0),
                        Some(Value::Integer(i)) => (i as f64).max(0.0),
                        _ => 0.0,
                    };
                    shared.scheduler.borrow_mut().push(Scheduled {
                        script: shared.running.get(),
                        thread,
                        at: now + secs,
                        wake: Wake::Wait { started: now },
                    });
                }
                // Parked until a signal / external event resumes it.
                _ => {}
            }
        }
        Err(e) => {
            shared.log_error(&e);
            return Err(crate::error_text::roblox_message(&e));
        }
    }
    let _ = lua;
    Ok(())
}

/// Advances time by `dt` and runs everything that became due.
pub fn step(lua: &Lua, shared: &Rc<Shared>, dt: f64) {
    let now = shared.time.get() + dt;
    shared.time.set(now);
    let due = shared.scheduler.borrow_mut().take_due(now);
    for item in due {
        // An earlier thread of this batch may have cancelled this one or destroyed its script.
        if item.thread.status() != ThreadStatus::Resumable
            || item.script.is_some_and(|s| !shared.dm.borrow().exists(s))
        {
            continue;
        }
        shared.run_as(item.script, || match item.wake {
            Wake::Wait { started } => resume(lua, shared, item.thread, now - started),
            Wake::Signal { live, .. } if !live.get() => (),
            Wake::Call(args) | Wake::Signal { args, .. } => resume(lua, shared, item.thread, args),
        });
    }
}

//! One child per request chain. The worker owns the pipes and reaps the process.
use std::{
    process::Child,
    sync::{Arc, Mutex},
};

#[derive(Default)]
struct State {
    stopped: bool,
    child: Option<Child>,
}

#[derive(Default, Clone)]
pub(super) struct Transport(Arc<Mutex<State>>);
pub(super) struct Cancel(Arc<Mutex<State>>);

impl Drop for Cancel {
    fn drop(&mut self) {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        state.stopped = true;
        if let Some(child) = state.child.as_mut() {
            let _ = child.kill();
        }
    }
}
impl Transport {
    pub fn guard(&mut self) -> Cancel {
        *self = Self::default();
        Cancel(self.0.clone())
    }
    pub fn stopped(&self) -> bool {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).stopped
    }
    pub fn attach(&self, mut child: Child) -> bool {
        let mut state = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if state.stopped || state.child.is_some() {
            drop(state);
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        state.child = Some(child);
        true
    }
    pub fn take(&self) -> Option<Child> {
        self.0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .child
            .take()
    }
}

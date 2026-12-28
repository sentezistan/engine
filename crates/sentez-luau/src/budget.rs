//! Execution budget of a Luau VM: a wall-clock limit per host entry and a memory limit per VM.
//! Limits come from `data/config/engine/luau_budget.toml`.

use mlua::{Error, Lua, VmState};
use serde::Deserialize;
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Messages {
    pub placeholder: String,
    pub timeout: String,
    pub time_abort: String,
    pub memory_abort: String,
    pub memory_error: String,
}

impl Messages {
    fn fill(&self, template: &str, limit: impl std::fmt::Display) -> String {
        template.replace(&self.placeholder, &limit.to_string())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
pub struct Budget {
    pub signal_rounds: usize,
    pub time_limit_ms: u64,
    pub memory_limit_mib: usize,
    pub bytes_per_mib: usize,
    pub interrupt_stride: u32,
    pub messages: Messages,
}

impl Budget {
    pub fn configured() -> Result<Self, String> {
        Self::parse(include_str!("../../../data/config/engine/luau_budget.toml"))
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        let budget: Self = toml::from_str(source).map_err(|e| format!("luau_budget.toml: {e}"))?;
        if budget.signal_rounds == 0
            || budget.time_limit_ms == 0
            || budget.memory_limit_mib == 0
            || budget.bytes_per_mib == 0
            || budget.interrupt_stride == 0
            || budget.messages.placeholder.is_empty()
            || budget.messages.memory_error.is_empty()
        {
            return Err("luau_budget.toml: every limit must be greater than zero".to_owned());
        }
        Ok(budget)
    }

    pub fn memory_bytes(&self) -> usize {
        self.memory_limit_mib.saturating_mul(self.bytes_per_mib)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbortKind {
    Time,
    Memory,
}

/// Why a VM was cut short; the host decides whether to discard it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Abort {
    pub kind: AbortKind,
    pub message: String,
}

pub(crate) struct Meter {
    budget: Budget,
    depth: Cell<u32>,
    deadline: Cell<Option<Instant>>,
    expired: Cell<bool>,
    strides: Cell<u32>,
    abort: Cell<Option<AbortKind>>,
}

/// Keeps one host entry open; the deadline starts with the outermost entry and ends with it.
pub(crate) struct Entry(Rc<Meter>);

impl Drop for Entry {
    fn drop(&mut self) {
        let depth = self.0.depth.get().saturating_sub(1);
        self.0.depth.set(depth);
        if depth == 0 {
            self.0.deadline.set(None);
        }
    }
}

impl Meter {
    pub fn new(budget: Budget) -> Rc<Self> {
        Rc::new(Self {
            budget,
            depth: Cell::new(0),
            deadline: Cell::new(None),
            expired: Cell::new(false),
            strides: Cell::new(0),
            abort: Cell::new(None),
        })
    }

    pub fn budget(&self) -> &Budget {
        &self.budget
    }

    pub fn install(self: &Rc<Self>, lua: &Lua) -> mlua::Result<()> {
        lua.set_memory_limit(self.budget.memory_bytes())?;
        let meter = self.clone();
        lua.set_interrupt(move |_| meter.poll());
        Ok(())
    }

    pub fn enter(self: &Rc<Self>) -> Entry {
        if self.depth.get() == 0 {
            self.deadline.set(Some(
                Instant::now() + Duration::from_millis(self.budget.time_limit_ms),
            ));
            self.expired.set(false);
            self.strides.set(0);
        }
        self.depth.set(self.depth.get() + 1);
        Entry(self.clone())
    }

    fn poll(&self) -> mlua::Result<VmState> {
        let Some(deadline) = self.deadline.get() else {
            return Ok(VmState::Continue);
        };
        if self.expired.get() {
            return Err(self.timeout());
        }
        let strides = self.strides.get() + 1;
        if strides < self.budget.interrupt_stride {
            self.strides.set(strides);
            return Ok(VmState::Continue);
        }
        self.strides.set(0);
        if Instant::now() < deadline {
            return Ok(VmState::Continue);
        }
        self.expired.set(true);
        self.abort.set(Some(AbortKind::Time));
        Err(self.timeout())
    }

    fn timeout(&self) -> Error {
        let messages = &self.budget.messages;
        Error::runtime(messages.fill(&messages.timeout, self.budget.time_limit_ms))
    }

    /// Records a memory-limit failure that reached the host as an error value.
    pub fn note(&self, error: &Error) {
        match error {
            Error::MemoryError(_) => self.abort.set(Some(AbortKind::Memory)),
            Error::CallbackError { cause, .. } => self.note(cause),
            Error::WithContext { cause, .. } => self.note(cause),
            _ => {}
        }
    }

    /// Records a memory-limit failure that a script caught itself, seen only as its error text.
    pub fn note_text(&self, text: &[u8]) {
        if text == self.budget.messages.memory_error.as_bytes() {
            self.abort.set(Some(AbortKind::Memory));
        }
    }

    pub fn take_abort(&self) -> Option<Abort> {
        let kind = self.abort.take()?;
        let messages = &self.budget.messages;
        let message = match kind {
            AbortKind::Time => messages.fill(&messages.time_abort, self.budget.time_limit_ms),
            AbortKind::Memory => {
                messages.fill(&messages.memory_abort, self.budget.memory_limit_mib)
            }
        };
        Some(Abort { kind, message })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_budget_is_valid() {
        let budget = Budget::configured().unwrap();
        assert!(budget.memory_bytes() > 0);
        assert!(budget.signal_rounds > 0);
    }

    #[test]
    fn zero_limits_are_rejected() {
        let shipped = include_str!("../../../data/config/engine/luau_budget.toml");
        let zeroed = shipped.replace("time_limit_ms = 500", "time_limit_ms = 0");
        assert_ne!(shipped, zeroed);
        assert!(Budget::parse(&zeroed).is_err());
        assert!(Budget::parse("time_limit_ms = 1").is_err());
    }

    #[test]
    fn nested_entries_share_one_deadline() {
        let meter = Meter::new(Budget::configured().unwrap());
        let outer = meter.enter();
        let first = meter.deadline.get();
        let inner = meter.enter();
        assert_eq!(first, meter.deadline.get());
        drop(inner);
        assert!(meter.deadline.get().is_some());
        drop(outer);
        assert!(meter.deadline.get().is_none());
    }
}

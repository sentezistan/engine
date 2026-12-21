//! What happened when the place's scripts were started: separate counts and the failing names.

use crate::diagnostics::{render, StartText};
use crate::log::LogKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureStage {
    /// The source did not compile.
    Compile,
    /// The coroutine could not be created.
    Start,
    /// The first slice (up to its first yield or its end) raised an error.
    Run,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScriptFailure {
    pub name: String,
    pub stage: FailureStage,
    pub message: String,
}

/// Counts are separate: `candidates` are enabled scripts in a running container, `started` compiled
/// and were resumed, `succeeded` started and finished or yielded without an error.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StartReport {
    pub candidates: usize,
    pub started: usize,
    pub succeeded: usize,
    pub failed: Vec<ScriptFailure>,
}

impl StartReport {
    pub(crate) fn record(&mut self, name: &str, outcome: crate::runtime::JobOutcome) {
        use crate::runtime::JobOutcome;
        self.candidates += 1;
        let (stage, message) = match outcome {
            JobOutcome::Ran => {
                self.started += 1;
                self.succeeded += 1;
                return;
            }
            JobOutcome::Run(message) => {
                self.started += 1;
                (FailureStage::Run, message)
            }
            JobOutcome::Compile(message) => (FailureStage::Compile, message),
            JobOutcome::Start(message) => (FailureStage::Start, message),
        };
        self.failed.push(ScriptFailure {
            name: name.to_owned(),
            stage,
            message,
        });
    }

    /// Output lines for the report: the summary, then the failing scripts if any.
    pub fn lines(&self, text: &StartText) -> Vec<(LogKind, String)> {
        let numbers = [
            self.candidates.to_string(),
            self.started.to_string(),
            self.succeeded.to_string(),
            self.failed.len().to_string(),
        ];
        let numbers: Vec<&str> = numbers.iter().map(String::as_str).collect();
        let kind = if self.failed.is_empty() {
            LogKind::Info
        } else {
            LogKind::Warning
        };
        let mut lines = vec![(kind, render(&text.summary, &numbers))];
        if !self.failed.is_empty() {
            let items: Vec<String> = self
                .failed
                .iter()
                .map(|f| {
                    let stage = match f.stage {
                        FailureStage::Compile => &text.compile,
                        FailureStage::Start => &text.start,
                        FailureStage::Run => &text.run,
                    };
                    render(&text.failure_item, &[&f.name, stage])
                })
                .collect();
            lines.push((
                LogKind::Warning,
                render(&text.failures, &[&items.join(&text.separator)]),
            ));
        }
        lines
    }
}

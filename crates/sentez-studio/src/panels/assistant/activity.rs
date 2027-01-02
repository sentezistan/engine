//! Only display labels and outcomes belong in the transcript.
use crate::config;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub(super) struct Entry {
    label: String,
    status: Status,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub(super) enum Status {
    Pending,
    Completed,
    Declined,
    Failed,
}

impl Status {
    pub fn from_result(value: &Value) -> Self {
        match value["error"].as_str() {
            Some(message) if message == config::ui_text().assistant.denied => Self::Declined,
            Some(_) => Self::Failed,
            None => Self::Completed,
        }
    }
}

impl Entry {
    pub fn start(label: String) -> Self {
        Self {
            label,
            status: Status::Pending,
        }
    }
    pub fn finish(&mut self, status: Status) {
        self.status = status;
    }
}

pub(super) fn show(ui: &mut egui::Ui, steps: &[Entry]) {
    if steps.is_empty() {
        return;
    }
    let t = &config::ui_text().assistant;
    ui.horizontal(|ui| {
        crate::ui::widgets::assistant::mark(ui);
        ui.strong(&t.assistant);
    });
    let pending = steps
        .last()
        .is_some_and(|entry| entry.status == Status::Pending);
    egui::CollapsingHeader::new(format!("{} ({})", t.tools, steps.len()))
        .id_salt("activity")
        .default_open(pending)
        .show(ui, |ui| {
            for step in steps {
                let label = match step.status {
                    Status::Pending => &t.tool_wait,
                    Status::Completed => &t.tool_completed,
                    Status::Declined => &t.tool_declined,
                    Status::Failed => &t.tool_failed,
                };
                ui.horizontal_wrapped(|ui| {
                    ui.label(&step.label);
                    ui.weak(label);
                });
            }
        });
}

#[test]
fn private_payloads_stay_out_of_activity() {
    let mut step = Entry::start(config::ui_text().assistant.read_tool.clone());
    step.finish(Status::from_result(
        &serde_json::json!({"source":"private"}),
    ));
    assert_eq!(step.status, Status::Completed);
    assert!(!serde_json::to_string(&step).unwrap().contains("private"));
}

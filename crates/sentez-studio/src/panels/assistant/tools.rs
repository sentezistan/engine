//! Explicit bridge between the provider thread and the editor-owned scene.
use super::{context, plan::Snapshot};
use crate::{config, session::EditorSession};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::{names as n, Variant};
use serde_json::{json, Value};
use std::{cell::RefCell, rc::Rc, sync::mpsc::Sender};

#[derive(serde::Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Tool {
    Api { classes: Vec<String> },
    ReadScript { index: usize },
    Play,
}

pub(super) struct Call {
    pub tool: Tool,
    pub response: Sender<Value>,
}

fn script(s: &EditorSession, index: usize) -> Option<(String, String)> {
    let dm = s.dm.borrow();
    let id = context::nodes(&dm).0.get(index)?.0;
    let Variant::String(code) = dm.property(id, n::Source)? else {
        return None;
    };
    Some((dm.full_name(id), code))
}

impl Call {
    pub fn approve(&self, ui: &mut egui::Ui, s: &EditorSession) -> Option<bool> {
        let t = &config::ui_text().assistant;
        let mut decision = None;
        super::card(ui, |ui| {
            ui.weak(&t.tools);
            match &self.tool {
                Tool::ReadScript { index } => {
                    ui.strong(&t.read_tool);
                    if let Some((path, code)) = script(s, *index) {
                        ui.label(path);
                        egui::ScrollArea::vertical()
                            .max_height(config::assistant().preview_height)
                            .show(ui, |ui| {
                                ui.monospace(code);
                            });
                    } else {
                        decision = Some(false);
                        return;
                    }
                }
                Tool::Play => {
                    ui.strong(&t.play_tool);
                    ui.label(&t.play_note);
                }
                Tool::Api { .. } => return,
            }
            ui.horizontal_wrapped(|ui| {
                if ui.button(&t.allow_tool).clicked() {
                    decision = Some(true)
                }
                if ui.button(&t.deny_tool).clicked() {
                    decision = Some(false)
                }
            });
        });
        decision
    }
    pub fn respond(self, s: &EditorSession, snapshot: &Snapshot, allow: bool) -> Option<Probe> {
        let t = &config::ui_text().assistant;
        let result = if !allow {
            json!({"error":t.denied})
        } else if *snapshot != Snapshot::new(s, snapshot.source) {
            json!({"error":t.stale})
        } else {
            match self.tool {
                Tool::Api { classes } => context::api(&classes),
                Tool::ReadScript { index } => match script(s, index) {
                    Some((path, code)) if code.len() <= config::assistant().source_limit => {
                        let issue = sentez_luau::check_syntax(&code)
                            .map(|e| json!({"line":e.line,"message":e.message}));
                        json!({"path":path,"source":code,"syntaxError":issue})
                    }
                    _ => json!({"error":t.no_script}),
                },
                Tool::Play => {
                    if let Some(probe) = Probe::start(s, self.response.clone()) {
                        return Some(probe);
                    }
                    json!({"error":t.bad_tool})
                }
            }
        };
        let _ = self.response.send(result);
        None
    }
}

pub(super) struct Probe {
    runtime: LuauRuntime,
    log: OutputLog,
    frames: usize,
    response: Sender<Value>,
    output: Option<Value>,
}
impl Drop for Probe {
    fn drop(&mut self) {
        if self.output.is_none() {
            self.runtime.shutdown();
        }
    }
}
impl Probe {
    fn start(s: &EditorSession, response: Sender<Value>) -> Option<Self> {
        let log = OutputLog::default();
        let dm = Rc::new(RefCell::new(s.dm.borrow().clone()));
        let runtime = LuauRuntime::new(dm, log.clone(), RunMode::Play).ok()?;
        runtime.set_studio(true);
        let report = runtime.run_scripts();
        for (kind, line) in runtime.report_lines(&report) {
            log.push(kind, line, 0.0)
        }
        Some(Self {
            runtime,
            log,
            frames: 0,
            response,
            output: None,
        })
    }
    pub fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        if self.frames < m.play_frames {
            self.runtime.step(1. / m.play_hz as f64);
            self.frames += 1;
            ui.add(egui::ProgressBar::new(
                self.frames as f32 / m.play_frames as f32,
            ));
            ui.ctx().request_repaint();
            return false;
        }
        let output = self.output.get_or_insert_with(|| {
            self.runtime.shutdown();
            let lines = self.log.with_lines(|lines| {
                lines
                    .iter()
                    .rev()
                    .take(m.log_limit)
                    .map(|line| {
                        let text: String = line.text.chars().take(m.log_chars).collect();
                        json!({"kind": format!("{:?}",line.kind), "text":text})
                    })
                    .collect::<Vec<_>>()
            });
            json!({"frames":m.play_frames,"outputNewestFirst":lines})
        });
        ui.strong(&t.share_output);
        ui.monospace(serde_json::to_string_pretty(output).unwrap_or_default());
        let decision = ui
            .horizontal_wrapped(|ui| {
                if ui.button(&t.allow_tool).clicked() {
                    Some(output.clone())
                } else if ui.button(&t.deny_tool).clicked() {
                    Some(json!({"error":t.denied}))
                } else {
                    None
                }
            })
            .inner;
        if let Some(result) = decision {
            let _ = self.response.send(result);
            return true;
        }
        false
    }
}

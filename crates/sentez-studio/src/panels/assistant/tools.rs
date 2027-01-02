//! Explicit bridge between the provider thread and the editor-owned scene.
use super::{context, plan::Snapshot};
use crate::{config, session::EditorSession};
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::{names as n, Variant};
use serde_json::{json, Value};
use std::{cell::RefCell, rc::Rc, sync::mpsc::Sender};

#[derive(serde::Deserialize)]
#[serde(untagged)]
pub(super) enum Command {
    Editor(Tool),
    Outline(super::outline::Action),
}

#[derive(serde::Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Tool {
    Api {
        classes: Vec<String>,
    },
    ReadScript {
        index: usize,
    },
    InspectInstance {
        index: usize,
        properties: Vec<String>,
    },
    SearchScripts {
        query: String,
    },
    SearchInstances {
        query: String,
    },
    #[serde(skip)]
    Results {
        data: Value,
        preview: String,
    },
    Play,
}

pub(super) struct Call {
    pub tool: Tool,
    pub response: Sender<Value>,
}

fn script(s: &EditorSession, index: usize) -> Option<(String, String)> {
    let dm = s.dm.borrow();
    let id = super::search::at(&dm, index)?;
    let Variant::String(code) = dm.property(id, n::Source)? else {
        return None;
    };
    Some((dm.full_name(id), code))
}

fn inspect(s: &EditorSession, index: usize, properties: &[String]) -> Value {
    let dm = s.dm.borrow();
    let Some(id) = super::search::at(&dm, index) else {
        return json!({"error":config::ui_text().assistant.bad_tool});
    };
    let class = dm.class(id).unwrap_or_default();
    let mut values = serde_json::Map::new();
    let limits = config::assistant();
    for name in properties.iter().take(limits.selection_limit) {
        if name.eq_ignore_ascii_case(n::Source)
            || !dm
                .db()
                .find_member(class, name)
                .is_some_and(|(_, member)| member.is_scriptable() && member.is_property())
        {
            continue;
        }
        let value = json!(dm.property(id, name));
        if value.to_string().len() <= limits.log_chars {
            values.insert(name.clone(), value);
        }
    }
    json!({"index":index,"class":class,"values":values})
}
impl Call {
    pub fn prepare(&mut self, s: &EditorSession) -> String {
        let t = &config::ui_text().assistant;
        let (query, scripts) = match &self.tool {
            Tool::SearchScripts { query } => (query, true),
            Tool::SearchInstances { query } => (query, false),
            Tool::Api { .. } => return t.api_tool.clone(),
            Tool::InspectInstance { .. } => return t.inspect_tool.clone(),
            Tool::ReadScript { .. } => return t.read_tool.clone(),
            Tool::Play => return t.play_tool.clone(),
            Tool::Results { .. } => return t.share_matches.clone(),
        };
        let title = if scripts {
            &t.search_scripts
        } else {
            &t.search_objects
        };
        let label = format!(
            "{title} · {}",
            query
                .chars()
                .take(config::assistant().name_limit)
                .collect::<String>()
        );
        let data = super::search::find(&s.dm.borrow(), query, scripts);
        let preview = serde_json::to_string_pretty(&data).unwrap_or_default();
        self.tool = Tool::Results { data, preview };
        label
    }
    pub fn approve(&self, ui: &mut egui::Ui, s: &EditorSession) -> Option<bool> {
        let t = &config::ui_text().assistant;
        let mut decision = None;
        super::card(ui, |ui| {
            ui.weak(&t.tools);
            match &self.tool {
                Tool::InspectInstance { index, properties } => {
                    ui.strong(&t.inspect_tool);
                    ui.monospace(
                        serde_json::to_string_pretty(&inspect(s, *index, properties))
                            .unwrap_or_default(),
                    );
                }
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
                Tool::Results { preview, .. } => {
                    ui.strong(&t.share_matches);
                    egui::ScrollArea::vertical()
                        .max_height(config::assistant().preview_height)
                        .show(ui, |ui| {
                            ui.monospace(preview);
                        });
                }
                Tool::Api { .. } | Tool::SearchScripts { .. } | Tool::SearchInstances { .. } => {
                    return
                }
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
                Tool::Results { data, .. } => data,
                Tool::SearchScripts { .. } | Tool::SearchInstances { .. } => {
                    json!({"error":t.bad_tool})
                }
                Tool::InspectInstance { index, properties } => inspect(s, index, &properties),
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

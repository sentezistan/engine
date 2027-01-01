//! Docked assistant. Only the editor thread can accept an edit.
mod context;
mod diff;
mod stream;
mod task;
#[cfg(windows)]
mod vault;
use task::{Answer, Event};
mod plan;
mod provider;
#[cfg(test)]
mod tests;

use crate::{config, session::EditorSession};
use egui::{ScrollArea, TextEdit, Ui};
use plan::{Operation, Plan, Snapshot};
use provider::Provider;
use std::sync::mpsc::{self, Receiver, TryRecvError};

struct Pending {
    reply: Receiver<Event>,
    partial: String,
    step: usize,
    snapshot: Snapshot,
    prompt: String,
}

#[derive(Default)]
pub(super) struct Assistant {
    provider: Provider,
    options: context::Options,
    #[cfg(windows)]
    vault_status: Option<String>,
    diffs: std::collections::BTreeMap<usize, String>,
    epoch: u64,
    source: bool,
    agent: bool,
    prompt: String,
    history: Vec<(String, String)>,
    pending: Option<Pending>,
    proposal: Option<(Snapshot, Plan)>,
    error: Option<String>,
}

impl Assistant {
    fn clear(&mut self) {
        self.history.clear();
        self.diffs.clear();
        self.options = Default::default();
        self.proposal = None;
        self.pending = None;
        self.error = None;
        self.source = false;
        self.prompt.clear();
    }

    fn send(&mut self, ctx: &egui::Context, s: &EditorSession) -> Result<(), String> {
        let snapshot = Snapshot::new(s, self.source);
        let prompt = self.prompt.trim().to_owned();
        let messages = context::messages(
            s,
            &snapshot,
            self.agent,
            &self.history,
            &prompt,
            &self.options,
        );
        let provider = self.provider.clone();
        let agent = self.agent;
        let multi = self.options.multi;
        let (sender, reply) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .spawn(move || task::run(provider, messages, agent, multi, sender, ctx))
            .map_err(|_| config::ui_text().assistant.failed.clone())?;
        self.pending = Some(Pending {
            reply,
            snapshot,
            partial: String::new(),
            step: 1,
            prompt,
        });
        self.prompt.clear();
        Ok(())
    }

    fn receive(&mut self, s: &EditorSession) -> Result<(), String> {
        let Some(pending) = &mut self.pending else {
            return Ok(());
        };
        let response = loop {
            match pending.reply.try_recv() {
                Ok(Event::Step(step)) => {
                    pending.partial.clear();
                    pending.step = step;
                }
                Ok(Event::Delta(chunk)) => pending.partial.push_str(&chunk),
                Ok(Event::Done(result)) => break result,
                Err(TryRecvError::Empty) => return Ok(()),
                Err(TryRecvError::Disconnected) => {
                    break Err(config::ui_text().assistant.failed.clone())
                }
            }
        };
        let Some(pending) = self.pending.take() else {
            return Ok(());
        };
        let reply = response.and_then(|answer| {
            let plan = match answer {
                Answer::Text(text) => return Ok(text),
                Answer::Edit(plan) => plan,
            };
            if pending.snapshot != Snapshot::new(s, pending.snapshot.source) {
                return Err(config::ui_text().assistant.stale.clone());
            }
            let message = plan.message.clone();
            if !plan.operations.is_empty() {
                self.diffs = diff::build(s, &pending.snapshot, &plan);
                self.proposal = Some((pending.snapshot, plan));
            }
            Ok(message)
        });
        match reply {
            Ok(message) => {
                if self.history.len() >= config::assistant().history_limit {
                    self.history.remove(0);
                }
                self.history.push((pending.prompt, message));
                Ok(())
            }
            Err(error) => {
                if self.prompt.is_empty() {
                    self.prompt = pending.prompt;
                }
                Err(error)
            }
        }
    }

    fn settings(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        egui::CollapsingHeader::new(&t.settings)
            .default_open(self.provider.base.is_empty())
            .show(ui, |ui| {
                if ui
                    .add(TextEdit::singleline(&mut self.provider.base).hint_text(&t.base))
                    .changed()
                {
                    self.provider.key.clear();
                    #[cfg(windows)]
                    {
                        self.vault_status = None;
                    }
                    self.clear();
                }
                ui.add(TextEdit::singleline(&mut self.provider.model).hint_text(&t.model));
                ui.add(
                    TextEdit::singleline(&mut self.provider.key)
                        .password(true)
                        .hint_text(&t.key),
                );
                let mut stream = !self.provider.disable_stream;
                ui.checkbox(&mut stream, &t.stream);
                self.provider.disable_stream = !stream;
                #[cfg(windows)]
                vault::controls(ui, &mut self.provider, &mut self.vault_status);
            });
    }

    fn review(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        let t = &config::ui_text().assistant;
        let Some((snapshot, plan)) = &self.proposal else {
            return;
        };
        ui.separator();
        ui.strong(format!("{} ({})", t.review, plan.operations.len()));
        ScrollArea::vertical()
            .id_salt("proposal")
            .max_height(config::assistant().preview_height)
            .show(ui, |ui| {
                for (index, operation) in plan.operations.iter().enumerate() {
                    ui.push_id(index, |ui| {
                        let props = match operation {
                            Operation::Create {
                                id,
                                class,
                                parent,
                                properties,
                            } => {
                                ui.strong(format!("+ {} · {} → {}", class, id, parent));
                                properties
                            }
                            Operation::Set { target, properties } => {
                                let name = snapshot
                                    .selection
                                    .get(*target)
                                    .map(|id| s.dm.borrow().full_name(*id))
                                    .unwrap_or_default();
                                ui.strong(format!("@{} · {}", target, name));
                                properties
                            }
                        };
                        for (key, value) in props {
                            ui.weak(key);
                            if key == sentez_types::names::Source {
                                if let Some(diff) = self.diffs.get(&index) {
                                    ui.add(
                                        egui::Label::new(egui::RichText::new(diff).monospace())
                                            .wrap(),
                                    );
                                    continue;
                                }
                            }
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(
                                        value
                                            .as_str()
                                            .map(str::to_owned)
                                            .unwrap_or_else(|| value.to_string()),
                                    )
                                    .monospace(),
                                )
                                .wrap(),
                            );
                        }
                        ui.separator();
                    });
                }
            });
        let mut close = false;
        ui.horizontal_wrapped(|ui| {
            if ui.button(&t.apply).clicked() {
                match snapshot.apply(s, plan) {
                    Ok(()) => {
                        close = true;
                        if let Some((_, message)) = self.history.last_mut() {
                            message.push('\n');
                            message.push_str(&t.done);
                        }
                    }
                    Err(error) => self.error = Some(error),
                }
            }
            close |= ui.button(&t.discard).clicked();
        });
        if close {
            self.diffs.clear();
            self.proposal = None;
            self.error = None;
        }
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if self.epoch != s.documents.epoch {
            self.clear();
            self.epoch = s.documents.epoch;
        }
        let t = &config::ui_text().assistant;
        if s.is_playing() {
            ui.weak(&t.unavailable);
            return;
        }
        if let Err(error) = self.receive(s) {
            self.error = Some(error);
        }
        ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.set_max_width(ui.available_width());
                self.settings(ui);
                ui.horizontal_wrapped(|ui| {
                    ui.selectable_value(&mut self.agent, false, &t.plan);
                    ui.selectable_value(&mut self.agent, true, &t.agent);
                    if ui.small_button(&t.clear).clicked() {
                        self.clear();
                    }
                });
                ui.separator();
                if self.history.is_empty() {
                    ui.weak(&t.empty);
                }
                for (index, (user, reply)) in self.history.iter().enumerate() {
                    if index + 1 == self.history.len() {
                        ui.strong(&t.you);
                        ui.label(user);
                        ui.strong(&t.assistant);
                        ui.label(reply);
                    } else {
                        ui.push_id(index, |ui| {
                            ui.collapsing(user.lines().next().unwrap_or_default(), |ui| {
                                ui.label(reply);
                            });
                        });
                    }
                }
                self.review(ui, s);
                if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error);
                }
                if let Some(pending) = &self.pending {
                    ui.label(&pending.prompt);
                    ui.weak(format!("{} {}", t.step, pending.step));
                    if !pending.partial.is_empty() {
                        ui.add(egui::Label::new(&pending.partial).wrap());
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.spinner();
                        ui.label(&t.busy);
                        if ui.button(&t.cancel).clicked() {
                            self.pending = None;
                        }
                    });
                } else if self.proposal.is_none() {
                    ui.separator();
                    ui.add(
                        TextEdit::multiline(&mut self.prompt)
                            .desired_width(f32::INFINITY)
                            .desired_rows(config::assistant().prompt_rows)
                            .char_limit(config::assistant().prompt_limit)
                            .hint_text(&t.hint),
                    );
                    ui.checkbox(&mut self.source, &t.source);
                    ui.checkbox(&mut self.options.tree, &t.tree);
                    ui.checkbox(&mut self.options.errors, &t.errors);
                    if self.agent {
                        ui.checkbox(&mut self.options.multi, &t.multi);
                    }
                    ui.small(&t.privacy);
                    if self.source || self.options.errors || self.options.tree {
                        ui.small(&t.privacy_extra);
                    }
                    if ui
                        .add_enabled(!self.prompt.trim().is_empty(), egui::Button::new(&t.send))
                        .clicked()
                    {
                        self.error = self.send(ui.ctx(), s).err();
                    }
                }
            });
    }
}

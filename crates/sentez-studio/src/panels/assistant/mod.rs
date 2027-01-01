//! Docked assistant. Only the editor thread can accept an edit.
mod composer;
mod context;
mod diff;
mod header;
mod messages;
mod models;
mod preview;
mod review;
mod settings;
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
use egui::{ScrollArea, Ui};
use plan::{Operation, Plan, Snapshot};
use provider::Provider;
use std::sync::mpsc::{self, Receiver, TryRecvError};

type History = Vec<(String, String)>;

#[derive(Default)]
struct Conversation {
    history: History,
    chats: Vec<History>,
    draft: String,
}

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
    settings: settings::Settings,
    chats: Vec<History>,
    conversations: std::collections::BTreeMap<String, Conversation>,
    diffs: std::collections::BTreeMap<usize, String>,
    epoch: u64,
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
        self.proposal = None;
        self.pending = None;
        self.error = None;
        self.prompt.clear();
    }

    fn send(&mut self, ctx: &egui::Context, s: &EditorSession) -> Result<(), String> {
        if self.proposal.is_some() || self.pending.is_some() {
            return Err(config::ui_text().assistant.review_pending.clone());
        }
        self.recall_key();
        self.diffs.clear();
        let snapshot = Snapshot::new(s, true);
        let prompt = self.prompt.trim().to_owned();
        let messages = context::messages(s, &snapshot, self.agent, &self.history, &prompt);
        let provider = self.provider.clone();
        let agent = self.agent;
        let (sender, reply) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .spawn(move || task::run(provider, messages, agent, sender, ctx))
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

    /// Drops the pending reply and gives the prompt back for editing.
    fn stop(&mut self) {
        if let Some(pending) = self.pending.take() {
            if self.prompt.is_empty() {
                self.prompt = pending.prompt;
            }
        }
    }

    fn new_chat(&mut self) {
        if !self.history.is_empty() {
            self.chats.insert(0, std::mem::take(&mut self.history));
            self.chats.truncate(config::assistant().history_count);
        }
        self.clear();
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if self.epoch != s.documents.epoch {
            self.clear();
            self.chats.clear();
            self.conversations.clear();
            self.epoch = s.documents.epoch;
        }
        let t = &config::ui_text().assistant;
        if s.is_playing() {
            ui.weak(&t.unavailable);
            return;
        }
        self.restore_provider();
        self.poll_models();
        if let Err(error) = self.receive(s) {
            self.error = Some(error);
        }
        ui.set_max_width(ui.available_width());
        if self.settings.open {
            let m = config::assistant();
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(m.icon_size, m.header_inset))
                .show(ui, |ui| self.provider_page(ui));
            return;
        }
        self.header(ui);
        let m = config::assistant();
        let input = self.input_height(ui);
        let compact = ui.available_width() - 2. * (m.header_inset + m.inset) < m.compact_width;
        let extra = if compact { m.action_height } else { 0. };
        let height = (ui.available_height() - m.compose_height - input - extra).max(0.);
        if height > 0. {
            ScrollArea::vertical()
                .id_salt("chat")
                .min_scrolled_height(height)
                .max_height(height)
                .auto_shrink([false, false])
                .stick_to_bottom(!self.history.is_empty() || self.pending.is_some())
                .show(ui, |ui| {
                    egui::Frame::none()
                        .inner_margin(egui::Margin {
                            left: m.content_margin,
                            right: m.content_margin,
                            top: m.header_inset,
                            bottom: m.gap,
                        })
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            if self.history.is_empty() && self.pending.is_none() {
                                self.welcome(ui, s);
                            }
                            for (user, reply) in &self.history {
                                messages::user(ui, user);
                                messages::reply(ui, reply);
                                ui.add_space(config::assistant().inset);
                            }
                            self.review(ui, s);
                            if let Some(error) = &self.error {
                                ui.colored_label(ui.visuals().error_fg_color, error);
                                if ui.button(&t.providers).clicked() {
                                    self.settings.open = true;
                                }
                            }
                            if let Some(p) = &self.pending {
                                messages::user(ui, &p.prompt);
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    if p.step > 1 {
                                        ui.weak(format!("{} {}", t.step, p.step));
                                    } else {
                                        ui.weak(&t.busy);
                                    }
                                });
                                ui.add(egui::Label::new(preview::visible(&p.partial)).wrap());
                            }
                        });
                });
        }
        self.composer(ui, s, input);
    }
}

fn card(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    let c = &config::theme().colors;
    let m = config::assistant();
    egui::Frame::none()
        .fill(crate::ui::rgb(c.panel_dark))
        .stroke(egui::Stroke::new(1_f32, crate::ui::rgb(c.divider)))
        .rounding(m.corner)
        .inner_margin(m.inset)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            body(ui)
        });
}

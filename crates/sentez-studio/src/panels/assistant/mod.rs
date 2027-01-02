//! Docked assistant. Only the editor thread can accept an edit.
mod activity;
mod attachments;
mod budget;
mod composer;
mod context;
mod context_meter;
mod diff;
mod function_calls;
mod header;
mod history;
mod markdown;
mod messages;
mod models;
mod native;
mod native_stream;
mod outline;
mod patch;
mod preview;
mod questions;
mod review;
mod search;
mod settings;
mod stream;
mod task;
mod tools;
mod transport;
#[cfg(windows)]
mod vault;
use task::{Answer, Event};
mod plan;
mod protocol;
mod provider;
#[cfg(test)]
mod tests;

use crate::{config, session::EditorSession};
use egui::{ScrollArea, Ui};
use plan::{Operation, Plan, Snapshot};
use provider::Provider;
use std::sync::mpsc::{self, Receiver, TryRecvError};

use history::History;

#[derive(Default)]
struct Conversation {
    history: History,
    chats: Vec<History>,
    draft: String,
}

struct Pending {
    _cancel: transport::Cancel,
    reply: Receiver<Event>,
    tool: Option<tools::Call>,
    probe: Option<tools::Probe>,
    partial: String,
    agent: bool,
    outline: Option<outline::Outline>,
    activity: Vec<activity::Entry>,
    questions: Option<questions::Form>,
    step: usize,
    snapshot: Snapshot,
    prompt: String,
}

#[derive(Default)]
pub(super) struct Assistant {
    pub(super) queued: Option<super::Draft>,
    provider: Provider,
    files: attachments::Draft,
    usage: Option<budget::Usage>,
    project: Option<std::path::PathBuf>,
    changed: bool,
    editing: Option<(usize, String)>,
    settings: settings::Settings,
    chats: Vec<History>,
    conversations: std::collections::BTreeMap<String, Conversation>,
    diffs: std::collections::BTreeMap<usize, String>,
    epoch: u64,
    agent: bool,
    prompt: String,
    history: History,
    picker: header::Picker,
    pending: Option<Pending>,
    proposal: Option<(Snapshot, Plan)>,
    error: Option<String>,
}

impl Assistant {
    pub(super) fn snapshot(&mut self, settings: bool) {
        self.settings.snapshot(settings);
    }
    pub(super) fn example_chat(&mut self, s: &EditorSession) {
        let [user, reply] = &config::ui_text().assistant.example_conversation;
        self.epoch = s.documents.epoch;
        self.project.clone_from(&s.path);
        self.history.turns.push((user.clone(), reply.clone()));
    }
    fn clear(&mut self) {
        self.usage = None;
        self.files = Default::default();
        self.history = History::default();
        self.picker = header::Picker::default();
        self.editing = None;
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
        let mut messages = context::messages(s, &snapshot, self.agent, &self.history, &prompt);
        if let Some(message) = messages.last_mut() {
            self.files.attach(message, self.provider.protocol)?;
        }
        let mut provider = self.provider.clone();
        let cancel = provider.transport.guard();
        let agent = self.agent;
        let (sender, reply) = mpsc::channel();
        let ctx = ctx.clone();
        std::thread::Builder::new()
            .spawn(move || task::run(provider, messages, agent, sender, ctx))
            .map_err(|_| config::ui_text().assistant.failed.clone())?;
        self.files = Default::default();
        self.pending = Some(Pending {
            _cancel: cancel,
            reply,
            tool: None,
            probe: None,
            snapshot,
            partial: String::new(),
            agent,
            outline: self.history.outline.clone(),
            activity: Vec::new(),
            questions: None,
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
                Ok(Event::Step(step, usage)) => {
                    self.usage = Some(usage);
                    pending.partial.clear();
                    pending.step = step;
                }
                Ok(Event::Questions(form)) => {
                    pending.partial.clear();
                    pending.activity.push(activity::Entry::start(
                        config::ui_text().assistant.questions.clone(),
                    ));
                    pending.questions = Some(form);
                }
                Ok(Event::Finished(status)) => {
                    if let Some(step) = pending.activity.last_mut() {
                        step.finish(status);
                    }
                }
                Ok(Event::Outline(action, response)) => {
                    pending.activity.push(activity::Entry::start(
                        config::ui_text().assistant.plan.clone(),
                    ));
                    pending.partial.clear();
                    let _ = response.send(action.apply(&mut pending.outline, pending.agent));
                }
                Ok(Event::Check(plan, response)) => {
                    let _ = response.send(patch::prepare(s, &pending.snapshot, plan));
                }
                Ok(Event::Tool(mut call)) => {
                    pending
                        .activity
                        .push(activity::Entry::start(call.prepare(s)));
                    pending.partial.clear();
                    if matches!(call.tool, tools::Tool::Api { .. }) {
                        pending.probe = call.respond(s, &pending.snapshot, true);
                    } else {
                        pending.tool = Some(call);
                    }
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
                self.changed = true;
                self.history.outline = pending.outline;
                self.history
                    .append((pending.prompt, message), pending.activity);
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

    fn prepare_draft(&mut self, s: &mut EditorSession) {
        let Some(draft) = self.queued.take() else {
            return;
        };
        if draft.epoch != s.documents.epoch || s.is_playing() {
            return;
        }
        self.settings.open = false;
        self.settings.hide_keys();
        if self.pending.is_some() || self.proposal.is_some() || self.editing.is_some() {
            self.error = Some(config::ui_text().assistant.review_pending.clone());
            return;
        }
        if let Some(id) = draft.target {
            if !s.dm.borrow().is_in_game(id) {
                self.error = Some(config::ui_text().assistant.stale.clone());
                return;
            }
            s.select(id, false);
        }
        if !self.prompt.is_empty() {
            self.prompt.push('\n');
        }
        self.prompt.push_str(&draft.prompt);
    }
    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        self.restore_provider();
        if self.epoch != s.documents.epoch || self.project != s.path {
            let first_save = self.epoch == s.documents.epoch
                && self.project.is_none()
                && (!self.history.turns.is_empty() || !self.chats.is_empty());
            self.project = s.path.clone();
            if first_save {
                self.changed = true;
            } else {
                self.clear();
                self.chats.clear();
                self.conversations.clear();
                self.epoch = s.documents.epoch;
                self.load_chat();
            }
        }
        let t = &config::ui_text().assistant;
        if s.is_playing() {
            ui.weak(&t.unavailable);
            return;
        }
        self.prepare_draft(s);
        if let Err(error) = self.files.poll() {
            self.error = Some(error);
        }
        self.poll_models();
        if let Err(error) = self.receive(s) {
            self.error = Some(error);
        }
        ui.set_max_width(ui.available_width());
        if self.settings.open {
            self.save_chat();
            let m = config::assistant();
            egui::Frame::none()
                .inner_margin(egui::Margin::symmetric(m.icon_size, m.header_inset))
                .show(ui, |ui| self.provider_page(ui));
            return;
        }
        self.header(ui);
        let m = config::assistant();
        let (input, footer, caption) = self.composer_size(ui);
        let meter = ui.available_height() >= footer + m.header_height + m.action_height
            && (self.usage.is_some()
                || !s.selection.is_empty()
                || !self.prompt.is_empty()
                || !self.history.turns.is_empty());
        let strip_height = if meter {
            m.tool_size + ui.spacing().item_spacing.y
        } else {
            0.
        };
        let height =
            (ui.available_height() - footer - strip_height - ui.spacing().item_spacing.y).max(0.);
        let mut action = None;
        if height > 0. {
            ScrollArea::vertical()
                .id_salt("chat")
                .min_scrolled_height(height)
                .max_height(height)
                .auto_shrink([false, false])
                .stick_to_bottom(!self.history.turns.is_empty() || self.pending.is_some())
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
                            if self.history.turns.is_empty() && self.pending.is_none() {
                                self.welcome(ui, s);
                            }
                            for (index, (user, reply)) in self.history.turns.iter().enumerate() {
                                ui.push_id(index, |ui| {
                                    messages::user(ui, user);
                                    if self.pending.is_none() && self.proposal.is_none() {
                                        if let Some((i, text)) = &mut self.editing {
                                            if *i == index {
                                                ui.add(
                                                    egui::TextEdit::multiline(text)
                                                        .desired_width(f32::INFINITY)
                                                        .char_limit(m.prompt_limit),
                                                );
                                                ui.horizontal_wrapped(|ui| {
                                                    if ui
                                                        .add_enabled(
                                                            !text.trim().is_empty(),
                                                            egui::Button::new(&t.branch),
                                                        )
                                                        .clicked()
                                                    {
                                                        action = Some((index, text.clone()))
                                                    }
                                                    if ui.button(&t.cancel_edit).clicked() {
                                                        action = Some((index, String::new()))
                                                    }
                                                });
                                            }
                                        } else {
                                            match messages::actions(ui, user, true, true) {
                                                Some(messages::Action::Retry) => {
                                                    action = Some((index, user.clone()))
                                                }
                                                Some(messages::Action::Edit) => {
                                                    self.editing = Some((index, user.clone()))
                                                }
                                                None => {}
                                            }
                                        }
                                    }
                                    if let Some(steps) = self.history.activity.get(index) {
                                        activity::show(ui, steps);
                                    }
                                    messages::reply(ui, reply);
                                    let _ = messages::actions(ui, reply, false, false);
                                });
                                ui.add_space(config::assistant().inset);
                            }
                            let outline = self
                                .pending
                                .as_ref()
                                .and_then(|p| p.outline.as_ref())
                                .or(self.history.outline.as_ref());
                            if let Some(outline) = outline {
                                let idle = self.pending.is_none()
                                    && self.proposal.is_none()
                                    && self.editing.is_none()
                                    && self.prompt.is_empty();
                                if outline.show(ui, idle) {
                                    self.agent = true;
                                    self.prompt.clone_from(&t.implement_prompt);
                                }
                            }
                            self.review(ui, s);
                            if let Some(error) = &self.error {
                                ui.colored_label(ui.visuals().error_fg_color, error);
                                if ui.button(&t.providers).clicked() {
                                    self.settings.open = true;
                                }
                            }
                            if let Some(p) = &mut self.pending {
                                messages::user(ui, &p.prompt);
                                activity::show(ui, &p.activity);
                                if let Some(form) = &mut p.questions {
                                    if form.show(ui) {
                                        p.questions = None;
                                        ui.ctx().request_repaint();
                                    }
                                    return;
                                }
                                ui.horizontal(|ui| {
                                    ui.spinner();
                                    if p.step > 1 {
                                        ui.weak(format!("{} {}", t.step, p.step));
                                    } else {
                                        ui.weak(&t.busy);
                                    }
                                });
                                if let Some(allow) =
                                    p.tool.as_ref().and_then(|call| call.approve(ui, s))
                                {
                                    if let Some(call) = p.tool.take() {
                                        p.probe = call.respond(s, &p.snapshot, allow);
                                        ui.ctx().request_repaint();
                                    }
                                } else if let Some(probe) = &mut p.probe {
                                    if probe.show(ui) {
                                        p.probe = None;
                                    }
                                } else if p.tool.is_none() {
                                    ui.add(egui::Label::new(preview::visible(&p.partial)).wrap());
                                }
                            }
                        });
                });
        }
        if let Some((index, text)) = action {
            self.editing = None;
            if !text.is_empty() {
                self.branch(index);
                self.prompt = text;
                self.error = self.send(ui.ctx(), s).err();
            }
        }
        if meter {
            self.context_strip(ui, s);
        }
        ui.add_enabled_ui(self.editing.is_none(), |ui| {
            ui.spacing_mut().item_spacing.y = 0.;
            self.composer(ui, s, input, caption);
        });
        self.save_chat();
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

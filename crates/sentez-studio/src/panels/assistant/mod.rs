//! Docked assistant. Only the editor thread can accept an edit.
mod context;
mod diff;
mod messages;
mod preview;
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
    settings: settings::Settings,
    chats: Vec<Vec<(String, String)>>,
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

    fn new_chat(&mut self) {
        if !self.history.is_empty() {
            self.chats.insert(0, std::mem::take(&mut self.history));
            self.chats.truncate(config::assistant().history_count);
        }
        self.clear();
    }

    fn header(&mut self, ui: &mut Ui) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        let side = m.tool_size;
        ui.horizontal(|ui| {
            ui.set_height(m.header_height);
            ui.add_space(m.header_inset);
            ui.spacing_mut().button_padding.x = m.inset;
            let title = self
                .history
                .first()
                .map(|(user, _)| {
                    user.chars()
                        .take(config::assistant().selection_limit / 2)
                        .collect::<String>()
                })
                .unwrap_or_else(|| t.clear.clone());
            ui.menu_button(format!("{title} ▾"), |ui| {
                ui.set_width(m.popup_width);
                ui.weak(&t.history);
                if ui.button(&t.clear).clicked() {
                    self.new_chat();
                    ui.close_menu();
                }
                let mut change = None;
                for (i, chat) in self.chats.iter().enumerate() {
                    ui.horizontal(|ui| {
                        if ui.small_button("×").on_hover_text(&t.remove).clicked() {
                            change = Some((i, false));
                        }
                        if ui
                            .selectable_label(
                                false,
                                chat[0]
                                    .0
                                    .chars()
                                    .take(config::assistant().selection_limit)
                                    .collect::<String>(),
                            )
                            .clicked()
                        {
                            change = Some((i, true));
                        }
                    });
                }
                if let Some((i, open)) = change {
                    let chat = self.chats.remove(i);
                    if open {
                        self.new_chat();
                        self.history = chat;
                    }
                    ui.close_menu();
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(m.header_inset);
                ui.menu_button("•••", |ui| {
                    ui.set_width(m.popup_width);
                    ui.weak(&t.provider_options);
                    if !self.provider.model.is_empty() {
                        ui.label(&self.provider.model);
                    }
                    ui.separator();
                    if ui.button(&t.providers).clicked() {
                        self.settings.open = true;
                        ui.close_menu();
                    }
                })
                .response
                .on_hover_text(&t.provider_options);
                if crate::ui::widgets::icon_button(ui, "plus", side, &t.clear).clicked() {
                    self.new_chat();
                }
                if self.pending.is_some() {
                    ui.spinner();
                } else {
                    let c = &config::theme().colors;
                    ui.colored_label(
                        crate::ui::rgb(if self.provider.model.is_empty() {
                            c.faint
                        } else {
                            c.accent
                        }),
                        "●",
                    )
                    .on_hover_text(&self.provider.model);
                }
            });
        });
        ui.separator();
    }

    fn composer(&mut self, ui: &mut Ui, s: &EditorSession) {
        let t = &config::ui_text().assistant;
        let focus = ui.make_persistent_id("composer");
        let m = config::assistant();
        let c = &config::theme().colors;
        let border = if ui.memory(|mem| mem.has_focus(focus)) {
            c.accent
        } else {
            c.divider
        };
        egui::Frame::none()
            .fill(crate::ui::rgb(c.panel_dark))
            .stroke(egui::Stroke::new(1_f32, crate::ui::rgb(border)))
            .rounding(m.corner)
            .inner_margin(m.inset)
            .show(ui, |ui| {
                let input = TextEdit::multiline(&mut self.prompt)
                    .id(focus)
                    .desired_width(f32::INFINITY)
                    .desired_rows(config::assistant().prompt_rows)
                    .char_limit(config::assistant().prompt_limit)
                    .frame(false)
                    .hint_text(&t.hint);
                let submit = ui
                    .add(input.return_key(egui::KeyboardShortcut::new(
                        egui::Modifiers::SHIFT,
                        egui::Key::Enter,
                    )))
                    .has_focus()
                    && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    ui.menu_button("+", |ui| {
                        ui.set_max_width(config::assistant().preview_height);
                        ui.strong(&t.context);
                        ui.checkbox(&mut self.source, &t.source);
                        ui.checkbox(&mut self.options.tree, &t.tree);
                        ui.checkbox(&mut self.options.errors, &t.errors);
                        if self.agent {
                            ui.checkbox(&mut self.options.multi, &t.multi);
                        }
                        ui.small(&t.privacy);
                        ui.small(&t.privacy_extra);
                    })
                    .response
                    .on_hover_text(&t.options);
                    ui.menu_button(if self.agent { &t.agent } else { &t.plan }, |ui| {
                        let plan = ui
                            .selectable_value(&mut self.agent, false, &t.plan)
                            .clicked();
                        let agent = ui
                            .selectable_value(&mut self.agent, true, &t.agent)
                            .clicked();
                        if plan || agent {
                            ui.close_menu();
                        }
                    })
                    .response
                    .on_hover_text(&t.empty);
                    self.model_menu(ui);
                    let busy = self.pending.is_some();
                    let label = if busy { "■" } else { "↑" };
                    let button = egui::Button::new(
                        egui::RichText::new(label)
                            .strong()
                            .color(crate::ui::rgb(config::theme().colors.selection_text)),
                    )
                    .fill(crate::ui::rgb(config::theme().colors.accent))
                    .min_size(egui::Vec2::splat(config::assistant().tool_size));
                    let click = ui
                        .add_enabled(busy || !self.prompt.trim().is_empty(), button)
                        .on_hover_text(if busy { &t.cancel } else { &t.send })
                        .clicked();
                    if busy {
                        if click {
                            self.pending = None;
                        }
                    } else if (click || submit) && !self.prompt.trim().is_empty() {
                        if self.provider.base.is_empty() || self.provider.model.is_empty() {
                            self.settings.open = true;
                        } else {
                            self.error = self.send(ui.ctx(), s).err();
                        }
                    }
                });
                if self.source
                    || self.options.tree
                    || self.options.errors
                    || self.agent && self.options.multi
                {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(
                                [
                                    self.source.then_some(t.source.as_str()),
                                    self.options.tree.then_some(t.tree.as_str()),
                                    self.options.errors.then_some(t.errors.as_str()),
                                    (self.agent && self.options.multi).then_some(t.multi.as_str()),
                                ]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join(" · "),
                            )
                            .small(),
                        )
                        .truncate(),
                    );
                }
            });
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if self.epoch != s.documents.epoch {
            self.clear();
            self.chats.clear();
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
            self.provider_page(ui);
            return;
        }
        self.header(ui);
        let reserve = if self.proposal.is_none() {
            config::assistant().compose_height
        } else {
            0.
        };
        let height = (ui.available_height() - reserve).max(config::assistant().tool_size);
        ScrollArea::vertical()
            .id_salt("chat")
            .max_height(height)
            .auto_shrink([false, false])
            .stick_to_bottom(true)
            .show(ui, |ui| {
                if self.history.is_empty() && self.pending.is_none() {
                    ui.add_space(config::assistant().inset);
                    ui.heading(&t.greeting);
                    ui.weak(&t.intro);
                    ui.add_space(config::assistant().inset);
                    if self.provider.base.is_empty() && ui.button(&t.providers).clicked() {
                        self.settings.open = true;
                    }
                    for example in &t.examples {
                        if ui.add(egui::Button::new(example).wrap()).clicked() {
                            self.prompt = example.clone();
                        }
                    }
                    ui.small(&t.privacy);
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
                    ui.weak(format!("{} {} · {}", t.step, p.step, t.busy));
                    ui.add(egui::Label::new(preview::visible(&p.partial)).wrap());
                }
            });
        if self.proposal.is_none() {
            self.composer(ui, s);
        }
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

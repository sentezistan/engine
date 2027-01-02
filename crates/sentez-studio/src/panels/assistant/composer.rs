use super::Assistant;
use crate::{
    config,
    session::EditorSession,
    ui::{
        rgb,
        widgets::assistant::{circle, suggestion},
    },
};
use egui::{Align, Layout, ScrollArea, TextEdit, Ui, Vec2};

fn content_width(width: f32) -> f32 {
    let m = config::assistant();
    (width - 2. * m.header_inset - m.header_inset - m.inset).max(1.)
}

impl Assistant {
    fn submit(&mut self, s: &EditorSession, ctx: &egui::Context) {
        let t = &config::ui_text().assistant;
        if self.pending.is_some() || self.files.busy() || self.prompt.trim().is_empty() {
            return;
        }
        if self.proposal.is_some() {
            self.error = Some(t.review_pending.clone());
            return;
        }
        if self.provider.base.trim().is_empty() || self.provider.model.trim().is_empty() {
            self.settings.open = true;
            return;
        }
        self.error = self.send(ctx, s).err();
    }

    fn starters(&mut self, ui: &mut Ui, s: &EditorSession) {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        ui.spacing_mut().item_spacing.y = m.field_gap;
        for ((icon, label), prompt) in m.chip_icons.iter().zip(&t.examples).zip(&t.prompts) {
            if suggestion(ui, icon, label).clicked() {
                self.prompt.clone_from(prompt);
                ui.close_menu();
                if !self.files.visible() {
                    self.submit(s, ui.ctx());
                }
            }
        }
    }

    pub(super) fn welcome(&mut self, ui: &mut Ui, s: &EditorSession) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        ui.label(egui::RichText::new(&t.greeting).size(m.greeting_font));
        ui.add_space(m.content_margin);
        self.starters(ui, s);
    }

    pub(super) fn composer_size(&self, ui: &Ui) -> (f32, f32, bool) {
        let m = config::assistant();
        let compact = content_width(ui.available_width()) < m.compact_width;
        let actions = m.action_height + if compact { m.gap + m.action_height } else { 0. };
        let padding = m.gap + m.chip_radius + m.inset + m.chip_radius;
        let files = if self.files.visible() {
            m.action_height + m.gap
        } else {
            0.
        };
        let fixed = padding + actions + m.gap + m.field_gap + files;
        let caption = ui.available_height() >= fixed + m.header_height + m.action_height;
        let reserved = fixed + if caption { m.caption_height } else { 0. };
        let input = self
            .input_height(ui)
            .min((ui.available_height() - reserved).max(1.));
        (input, reserved + input, caption)
    }
    fn input_height(&self, ui: &Ui) -> f32 {
        let m = config::assistant();
        let width = content_width(ui.available_width());
        let font = egui::FontId::proportional(m.message_size);
        let min = ui.fonts(|f| f.row_height(&font)) * m.prompt_rows as f32;
        let text = ui
            .painter()
            .layout(self.prompt.clone(), font, ui.visuals().text_color(), width);

        text.size()
            .y
            .max(min)
            .min(m.max_input_height.min(ui.available_height() / 2.).max(min))
    }

    pub(super) fn composer(&mut self, ui: &mut Ui, s: &EditorSession, height: f32, caption: bool) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        let c = &config::theme().colors;
        let compact = content_width(ui.available_width()) < m.compact_width;
        let idle = self.pending.is_none() && self.proposal.is_none();
        let id = ui.make_persistent_id("composer");
        let border = if ui.memory(|mem| mem.has_focus(id)) {
            c.accent
        } else {
            c.divider
        };
        egui::Frame::none()
            .inner_margin(egui::Margin {
                left: m.header_inset,
                right: m.header_inset,
                top: m.gap,
                bottom: m.chip_radius,
            })
            .show(ui, |ui| {
                egui::Frame::none()
                    .fill(rgb(c.panel_dark))
                    .rounding(m.corner)
                    .inner_margin(egui::Margin {
                        left: m.header_inset,
                        right: m.inset,
                        top: m.inset,
                        bottom: m.chip_radius,
                    })
                    .stroke(egui::Stroke::new(1_f32, rgb(border)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = Vec2::splat(m.gap);
                        if self.files.visible() {
                            self.files.show(ui);
                        }
                        let enter = ScrollArea::vertical()
                            .id_salt("draft")
                            .min_scrolled_height(height)
                            .max_height(height)
                            .show(ui, |ui| {
                                let input = TextEdit::multiline(&mut self.prompt)
                                    .id(id)
                                    .margin(Vec2::ZERO)
                                    .desired_width(f32::INFINITY)
                                    .desired_rows(m.prompt_rows)
                                    .char_limit(m.prompt_limit)
                                    .frame(false)
                                    .font(egui::FontId::proportional(m.message_size))
                                    .hint_text(
                                        egui::RichText::new(&t.hint)
                                            .size(m.message_size)
                                            .color(rgb(c.text_dim)),
                                    )
                                    .return_key(egui::KeyboardShortcut::new(
                                        egui::Modifiers::SHIFT,
                                        egui::Key::Enter,
                                    ));
                                ui.add(input).has_focus()
                                    && ui.input_mut(|i| {
                                        i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                    })
                            })
                            .inner;
                        if enter {
                            self.submit(s, ui.ctx());
                        }
                        ui.add_space(m.field_gap);
                        if compact {
                            ui.add_enabled_ui(idle, |ui| self.model_menu(ui));
                        }
                        ui.horizontal(|ui| {
                            let quick = ui
                                .add_enabled_ui(idle, |ui| circle(ui, "plus", &t.quick, false))
                                .inner;
                            let popup = quick.id.with("quick");
                            if quick.clicked() {
                                ui.memory_mut(|mem| mem.toggle_popup(popup));
                            }
                            egui::popup::popup_above_or_below_widget(
                                ui,
                                popup,
                                &quick,
                                egui::AboveOrBelow::Above,
                                egui::PopupCloseBehavior::CloseOnClickOutside,
                                |ui| {
                                    ui.set_width(m.popup_width);
                                    if ui
                                        .add_enabled_ui(!self.files.busy(), |ui| {
                                            suggestion(ui, "paperclip", &t.attach_files)
                                        })
                                        .inner
                                        .clicked()
                                    {
                                        ui.memory_mut(|mem| mem.close_popup());
                                        self.error = self.files.pick(ui.ctx().clone()).err();
                                    }
                                    ui.separator();
                                    self.starters(ui, s);
                                },
                            );
                            if ui
                                .add_enabled_ui(idle, |ui| {
                                    circle(ui, "adjustments-horizontal", &t.providers, false)
                                })
                                .inner
                                .clicked()
                            {
                                self.settings.open = true;
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let busy = self.pending.is_some();
                                let (icon, tip) = if busy {
                                    ("square-filled", &t.cancel)
                                } else {
                                    ("arrow-up", &t.send)
                                };
                                let enabled = busy
                                    || (!self.files.busy()
                                        && !self.prompt.trim().is_empty()
                                        && self.proposal.is_none());
                                if ui
                                    .add_enabled_ui(enabled, |ui| circle(ui, icon, tip, true))
                                    .inner
                                    .clicked()
                                {
                                    if busy {
                                        self.stop()
                                    } else {
                                        self.submit(s, ui.ctx())
                                    }
                                }
                                ui.add_enabled_ui(idle, |ui| {
                                    let mode = if self.agent { &t.agent } else { &t.plan };
                                    let limit = ui.available_width();
                                    crate::ui::widgets::assistant::menu(
                                        ui,
                                        mode,
                                        limit,
                                        true,
                                        |ui| {
                                            ui.set_width(m.popup_width);
                                            for (value, name, hint) in [
                                                (true, &t.agent, &t.agent_hint),
                                                (false, &t.plan, &t.plan_hint),
                                            ] {
                                                if ui
                                                    .add(
                                                        egui::Button::new(format!(
                                                            "{name}\n{hint}"
                                                        ))
                                                        .selected(self.agent == value)
                                                        .wrap()
                                                        .min_size(egui::vec2(
                                                            ui.available_width(),
                                                            m.header_height,
                                                        ))
                                                        .rounding(m.chip_radius),
                                                    )
                                                    .clicked()
                                                {
                                                    self.agent = value;
                                                    ui.memory_mut(|mem| mem.close_popup());
                                                }
                                            }
                                        },
                                    )
                                    .on_hover_text(&t.empty);
                                });
                                if !compact {
                                    ui.add_enabled_ui(idle, |ui| self.model_menu(ui));
                                }
                            });
                        });
                    });
            });
        if caption {
            let name = self.settings.label();
            let label = if name.is_empty() { &t.providers } else { name };
            let detail = if self.settings.fetch.is_some() {
                &t.busy
            } else if self.provider.model.trim().is_empty() {
                &t.not_configured
            } else {
                &self.provider.model
            };
            let caption = if self.provider.protocol == super::protocol::Protocol::Responses {
                [
                    label,
                    t.protocols[self.provider.protocol as usize].as_str(),
                    detail.as_str(),
                ]
                .join(&t.caption_separator)
            } else {
                [label, detail.as_str()].join(&t.caption_separator)
            };
            ui.add_sized(
                [ui.available_width(), m.caption_height],
                egui::Label::new(
                    egui::RichText::new(&caption)
                        .size(m.caption_font)
                        .color(rgb(c.text_dim)),
                )
                .truncate(),
            )
            .on_hover_text(caption);
        }
    }
}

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

impl Assistant {
    fn submit(&mut self, s: &EditorSession, ctx: &egui::Context) {
        let t = &config::ui_text().assistant;
        if self.pending.is_some() || self.prompt.trim().is_empty() {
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
        for ((icon, label), prompt) in m.chip_icons.iter().zip(&t.examples).zip(&t.prompts) {
            if suggestion(ui, icon, label).clicked() {
                self.prompt.clone_from(prompt);
                ui.close_menu();
                self.submit(s, ui.ctx());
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

    pub(super) fn input_height(&self, ui: &Ui) -> f32 {
        let m = config::assistant();
        let width = (ui.available_width() - 2. * (m.header_inset + m.inset)).max(1.);
        let font = egui::TextStyle::Body.resolve(ui.style());
        let text = ui
            .painter()
            .layout(self.prompt.clone(), font, ui.visuals().text_color(), width);
        let min = ui.text_style_height(&egui::TextStyle::Body) * m.prompt_rows as f32;
        text.size()
            .y
            .max(min)
            .min(m.max_input_height.min(ui.available_height() / 2.).max(min))
    }

    pub(super) fn composer(&mut self, ui: &mut Ui, s: &EditorSession, height: f32) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        let c = &config::theme().colors;
        let id = ui.make_persistent_id("composer");
        let border = if ui.memory(|mem| mem.has_focus(id)) {
            c.accent
        } else {
            c.divider
        };
        egui::Frame::none()
            .inner_margin(egui::Margin::symmetric(m.header_inset, m.gap))
            .show(ui, |ui| {
                egui::Frame::none()
                    .fill(rgb(c.panel_dark))
                    .rounding(m.corner)
                    .inner_margin(m.inset)
                    .stroke(egui::Stroke::new(1_f32, rgb(border)))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.spacing_mut().item_spacing = Vec2::splat(m.gap);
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
                                    .hint_text(&t.hint)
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
                        let compact = ui.available_width() < m.compact_width;
                        if compact {
                            self.model_menu(ui);
                        }
                        ui.horizontal(|ui| {
                            let quick = circle(ui, "plus", &t.quick, false);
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
                                    self.starters(ui, s);
                                },
                            );
                            if circle(ui, "adjustments-horizontal", &t.providers, false).clicked() {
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
                                    || (!self.prompt.trim().is_empty() && self.proposal.is_none());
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
                                let mode = if self.agent { &t.agent } else { &t.plan };
                                let limit = ui.available_width();
                                crate::ui::widgets::assistant::menu(ui, mode, limit, |ui| {
                                    for (value, name) in [(true, &t.agent), (false, &t.plan)] {
                                        if ui
                                            .selectable_value(&mut self.agent, value, name)
                                            .clicked()
                                        {
                                            ui.memory_mut(|mem| mem.close_popup());
                                        }
                                    }
                                })
                                .on_hover_text(&t.empty);
                                if !compact {
                                    self.model_menu(ui);
                                }
                            });
                        });
                    });
            });
    }
}

//! Chat transcript with selectable text and copyable fenced code.
use crate::{config, ui::rgb};
use egui::{Align, Frame, Label, Layout, RichText, Ui};

pub(super) fn user(ui: &mut Ui, text: &str) {
    let m = config::assistant();
    let c = &config::theme().colors;
    let max = (ui.available_width() * m.bubble_fraction - m.header_inset * 2.).max(1.);
    let width = ui
        .painter()
        .layout(
            text.to_owned(),
            egui::FontId::proportional(m.message_size),
            rgb(c.text),
            max,
        )
        .size()
        .x
        .ceil();
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        Frame::none()
            .fill(rgb(c.panel_alt))
            .rounding(m.corner)
            .inner_margin(egui::Margin::symmetric(m.header_inset, m.chip_radius))
            .show(ui, |ui| {
                ui.set_width((width + 2.).min(max));
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(
                        Label::new(RichText::new(text).size(m.message_size))
                            .wrap()
                            .selectable(true),
                    );
                });
            });
    });
}

pub(super) fn reply(ui: &mut Ui, text: &str) {
    let t = &config::ui_text().assistant;
    let m = config::assistant();

    for (index, block) in text.split("```").enumerate() {
        if index % 2 == 0 {
            super::markdown::render(ui, block.trim());
        } else {
            let (lang, code) = block.split_once('\n').unwrap_or(("", block));
            super::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.weak(lang);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if crate::ui::widgets::assistant::text_action(ui, &t.copy_code).clicked() {
                            ui.ctx().copy_text(code.to_owned());
                        }
                    });
                });
                ui.separator();
                ui.add(
                    Label::new(
                        if matches!(lang.trim().to_ascii_lowercase().as_str(), "lua" | "luau")
                            && code.len() <= config::assistant().source_limit
                        {
                            let id = ui.id().with((index, m.code_font.to_bits()));
                            ui.ctx().data_mut(|data| {
                                let cached = data.get_temp_mut_or_insert_with(
                                    id,
                                    egui::text::LayoutJob::default,
                                );
                                if cached.text != code.trim_end() {
                                    *cached = crate::script_editor::highlight_snippet(
                                        code.trim_end(),
                                        &egui::FontId::monospace(m.code_font),
                                    );
                                }
                                cached.clone()
                            })
                        } else {
                            egui::text::LayoutJob::simple(
                                code.trim_end().to_owned(),
                                egui::FontId::monospace(m.code_font),
                                rgb(config::theme().colors.text),
                                ui.available_width(),
                            )
                        },
                    )
                    .wrap()
                    .selectable(true),
                );
            });
        }
    }
}

#[derive(PartialEq)]
pub(super) enum Action {
    Edit,
    Retry,
}

pub(super) fn actions(ui: &mut Ui, text: &str, user: bool, editable: bool) -> Option<Action> {
    use crate::ui::widgets::assistant::text_action;
    let m = config::assistant();
    let t = &config::ui_text().assistant;
    let id = ui.id().with((user, text));
    let now = ui.input(|i| i.time);
    let copied = ui.data(|d| d.get_temp::<f64>(id).is_some_and(|until| now < until));
    let raw = id.with("raw");
    let mut selecting = ui.data(|d| d.get_temp::<bool>(raw).unwrap_or_default());
    let mut action = None;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().button_padding = egui::vec2(m.gap, 0.);
        ui.spacing_mut().item_spacing.x = m.field_gap;
        let mut row = |ui: &mut Ui| {
            if text_action(ui, if copied { &t.copied } else { &t.copy }).clicked() {
                ui.ctx().copy_text(text.to_owned());
                ui.data_mut(|d| d.insert_temp(id, now + 1.));
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs(1));
            }
            if text_action(
                ui,
                if selecting {
                    &t.raw_close
                } else {
                    &t.select_text
                },
            )
            .clicked()
            {
                selecting = !selecting;
                ui.data_mut(|d| d.insert_temp(raw, selecting));
            }
            if editable {
                if text_action(ui, &t.edit_prompt).clicked() {
                    action = Some(Action::Edit)
                }
                if text_action(ui, &t.retry).clicked() {
                    action = Some(Action::Retry)
                }
            }
        };
        if user {
            ui.with_layout(
                Layout::right_to_left(Align::Center).with_main_wrap(true),
                row,
            );
        } else {
            row(ui);
        }
    });
    if selecting {
        egui::ScrollArea::vertical()
            .id_salt(raw)
            .max_height(m.preview_height)
            .show(ui, |ui| {
                let mut raw_text = text;
                ui.add(
                    egui::TextEdit::multiline(&mut raw_text)
                        .font(egui::FontId::monospace(m.code_font))
                        .desired_width(f32::INFINITY),
                );
            });
    }
    action
}
#[test]
fn wrapped_conversation_with_multiple_code_blocks() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_width(250.);
            user(ui, "Create a platform");
            let start = ui.cursor().top();
            let _ = actions(ui, "Create a platform", true, true);
            assert!(ui.cursor().top() - start < config::assistant().header_height * 2.);
            reply(ui, "First\n```luau\nprint(1)\n```\n```luau\nprint(2)\n```");
        });
    });
}

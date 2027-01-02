//! Chat transcript with selectable text and copyable fenced code.
use crate::{config, ui::rgb};
use egui::{Align, Frame, Label, Layout, RichText, Ui};

pub(super) fn user(ui: &mut Ui, text: &str) {
    let m = config::assistant();
    let c = &config::theme().colors;
    let max = (ui.available_width() * m.bubble_fraction - m.inset * 2.).max(1.);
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
            .inner_margin(m.inset)
            .show(ui, |ui| {
                ui.set_max_width(width.min(max));
                ui.add(
                    Label::new(RichText::new(text).size(m.message_size))
                        .wrap()
                        .selectable(true),
                );
            });
    });
}

pub(super) fn reply(ui: &mut Ui, text: &str) {
    let t = &config::ui_text().assistant;
    let m = config::assistant();
    ui.horizontal(|ui| {
        crate::ui::widgets::assistant::mark(ui);
        ui.strong(&t.assistant);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if crate::ui::widgets::icon_button(ui, "copy", m.tool_size, &t.copy).clicked() {
                ui.ctx().copy_text(text.to_owned());
            }
        });
    });
    for (index, block) in text.split("```").enumerate() {
        if index % 2 == 0 {
            super::markdown::render(ui, block.trim());
        } else {
            let (lang, code) = block.split_once('\n').unwrap_or(("", block));
            super::card(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.weak(lang);
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(&t.copy_code).clicked() {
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

#[test]
fn wrapped_conversation_with_multiple_code_blocks() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.set_width(250.);
            user(ui, "Create a platform");
            reply(ui, "First\n```luau\nprint(1)\n```\n```luau\nprint(2)\n```");
        });
    });
}

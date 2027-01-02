//! Markdown code fences have their own horizontal scroll area and copy action.
use crate::{
    config,
    ui::{rgb, widgets::icon_button},
};
use egui::{text::LayoutJob, Align, FontId, Frame, Label, Layout, Margin, RichText, Ui};

fn highlight(ui: &Ui, language: &str, code: &str) -> LayoutJob {
    let m = config::assistant();
    let font = FontId::monospace(m.code_font);
    if code.len() <= m.source_limit
        && matches!(language.to_ascii_lowercase().as_str(), "lua" | "luau")
    {
        let id = ui.id().with(("highlight", m.code_font.to_bits()));
        return ui.ctx().data_mut(|data| {
            let cached = data.get_temp_mut_or_insert_with(id, LayoutJob::default);
            if cached.text != code {
                *cached = crate::script_editor::highlight_snippet(code, &font);
                cached.wrap.max_width = f32::INFINITY;
            }
            cached.clone()
        });
    }
    LayoutJob::simple(
        code.to_owned(),
        font,
        rgb(config::theme().colors.text),
        f32::INFINITY,
    )
}

fn show(ui: &mut Ui, language: &str, code: &str) {
    let t = &config::ui_text().assistant;
    let m = config::assistant();
    let c = &config::theme().colors;
    let label = language.split_whitespace().next().unwrap_or(&t.code_label);
    ui.add_space(m.gap);
    Frame::none()
        .fill(rgb(c.bg))
        .rounding(m.chip_radius)
        .stroke(egui::Stroke::new(1., rgb(c.divider)))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.;
            Frame::none()
                .fill(rgb(c.panel_dark))
                .rounding(egui::Rounding {
                    nw: m.chip_radius,
                    ne: m.chip_radius,
                    sw: 0.,
                    se: 0.,
                })
                .inner_margin(Margin::symmetric(m.inset, m.gap))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            let id = ui.id().with("copied");
                            let now = ui.input(|i| i.time);
                            let copied =
                                ui.data(|d| d.get_temp::<f64>(id).is_some_and(|until| now < until));
                            let (icon, hint) = if copied {
                                ("check", &t.copied)
                            } else {
                                ("copy", &t.copy_code)
                            };
                            if icon_button(ui, icon, m.caption_height, hint).clicked() {
                                ui.ctx().copy_text(code.to_owned());
                                ui.data_mut(|d| d.insert_temp(id, now + 1.));
                                ui.ctx()
                                    .request_repaint_after(std::time::Duration::from_secs(1));
                            }
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(label)
                                            .size(m.caption_font)
                                            .color(rgb(c.text_dim)),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    });
                });
            Frame::none()
                .inner_margin(Margin::symmetric(m.inset, m.chip_radius))
                .show(ui, |ui| {
                    egui::ScrollArea::horizontal()
                        .id_salt("code")
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            let job = highlight(ui, label, code);
                            ui.add(Label::new(job).extend().selectable(true));
                        });
                });
        });
    ui.add_space(m.gap);
}

fn fence(line: &str) -> Option<(&str, &str)> {
    let line = line.trim();
    let first = line.as_bytes().first()?;
    if !matches!(first, b'`' | b'~') {
        return None;
    }
    let len = line.bytes().take_while(|b| b == first).count();
    if len < "```".len() {
        return None;
    }
    let (marker, language) = line.split_at(len);
    (!language.contains(marker)).then_some((marker, language))
}

pub(super) fn render(ui: &mut Ui, text: &str) {
    let mut start = 0;
    let mut offset = 0;
    let mut open: Option<(&str, &str)> = None;
    for line in text.split_inclusive('\n') {
        let next = offset + line.len();
        if let Some((marker, language)) = open {
            if line
                .trim()
                .strip_prefix(marker)
                .is_some_and(|tail| tail.bytes().all(|b| b == marker.as_bytes()[0]))
            {
                let code = text[start..offset].trim_end_matches(['\r', '\n']);
                ui.push_id(start, |ui| show(ui, language, code));
                open = None;
                start = next;
            }
        } else if let Some(f) = fence(line) {
            super::markdown::render(ui, text[start..offset].trim());
            open = Some(f);
            start = next;
        }
        offset = next;
    }
    if let Some((_, language)) = open {
        ui.push_id(start, |ui| show(ui, language, &text[start..]));
    } else {
        super::markdown::render(ui, text[start..].trim());
    }
}

#[test]
fn fences_must_start_a_line_and_allow_tildes() {
    assert_eq!(fence("  ~~~luau\r\n"), Some(("~~~", "luau")));
    assert!(fence("some ```inline```").is_none());
    assert!(fence("```inline```").is_none());
    assert_eq!(fence("````lua"), Some(("````", "lua")));
}

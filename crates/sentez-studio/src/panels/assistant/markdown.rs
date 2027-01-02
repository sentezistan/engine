//! Passive Markdown. Provider text must never fetch remote images or launch URLs.
use crate::{config, ui::rgb};
use egui::{text::LayoutJob, FontId, TextFormat, Ui};

fn inline(mut input: &str, size: f32, mut color: egui::Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let m = config::assistant();
    let c = &config::theme().colors;
    if let Some(rest) = input.strip_prefix("> ") {
        color = rgb(c.text_dim);
        input = rest;
        job.append(
            "│ ",
            0.,
            TextFormat::simple(FontId::proportional(size), rgb(c.accent)),
        );
    }
    let normal = TextFormat::simple(FontId::proportional(size), color);
    while !input.is_empty() {
        let Some(start) = input.find(['`', '*', '_']) else {
            job.append(input, 0., normal.clone());
            break;
        };
        let (before, rest) = input.split_at(start);
        job.append(before, 0., normal.clone());
        let marker = if rest.starts_with("**") || rest.starts_with("__") {
            &rest[..2]
        } else {
            &rest[..1]
        };
        let tail = &rest[marker.len()..];
        let end = tail.find(marker).filter(|&i| {
            i > 0
                && !tail[..i].starts_with(char::is_whitespace)
                && !(marker == "_" && before.ends_with(char::is_alphanumeric))
        });
        if let Some(end) = end {
            let mut style = normal.clone();
            match marker {
                "`" => {
                    style.font_id = FontId::monospace(m.code_font);
                    style.background = rgb(c.panel_alt);
                }
                "**" | "__" => {
                    style.color = rgb(c.text);
                    style.font_id = FontId::proportional(size + 1.);
                }
                _ => style.italics = true,
            }
            job.append(&tail[..end], 0., style);
            input = &tail[end + marker.len()..];
        } else {
            job.append(marker, 0., normal.clone());
            input = tail;
        }
    }
    job
}

pub(super) fn render(ui: &mut Ui, text: &str) {
    let m = config::assistant();
    let c = &config::theme().colors;
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            ui.add_space(m.gap);
            continue;
        }
        if matches!(line, "---" | "***" | "___") {
            ui.separator();
            continue;
        }
        let mut size = m.message_size;
        let mut body = line;
        if let Some((marks, title)) = line.split_once(' ') {
            if marks.starts_with('#') && marks.chars().all(|ch| ch == '#') {
                size = if marks.len() == 1 {
                    m.title_font
                } else {
                    m.subhead_font
                };
                body = title;
                ui.add_space(m.gap);
            }
        }
        let bullet = body
            .strip_prefix("- ")
            .or_else(|| body.strip_prefix("* "))
            .or_else(|| body.strip_prefix("+ "));
        let display = bullet.map(|item| format!("• {item}"));
        let job = inline(display.as_deref().unwrap_or(body), size, rgb(c.text));
        ui.add(egui::Label::new(job).wrap().selectable(true));
    }
}

#[test]
fn preserves_identifiers_and_literal_code() {
    let job = inline("**Hi** `x_y * z` a_b_c *test*", 13., egui::Color32::WHITE);
    assert_eq!(job.text, "Hi x_y * z a_b_c test");
    assert!(job.sections.last().unwrap().format.italics);
}

use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{icon_button, popup_menu, LogText, MenuEntry};
use egui::{text_selection::CCursorRange, FontId, TextEdit, Ui};
use sentez_luau::{LogContext, LogKind};

fn kinds() -> [&'static str; 5] {
    [
        sentez_types::text::get("studio_output.all_messages"),
        sentez_types::text::get("studio_output.output"),
        sentez_types::text::get("studio_output.info"),
        sentez_types::text::get("studio_output.warnings"),
        sentez_types::text::get("studio_output.errors"),
    ]
}
fn contexts() -> [&'static str; 4] {
    [
        sentez_types::text::get("studio_output.all_contexts"),
        sentez_types::text::get("studio_output.server"),
        sentez_types::text::get("studio_output.client"),
        crate::config::editor_defaults().window_title.as_str(),
    ]
}

type ViewKey = (u64, usize, usize, String, bool, bool);

#[derive(Default)]
pub struct Output {
    kind: usize,
    context: usize,
    filter: String,
    timestamps: bool,
    show_context: bool,
    text: LogText,
    /// Source location of each shown row, if it names one.
    links: Vec<Option<(String, usize)>>,
    view_key: Option<ViewKey>,
}

fn context_shown(filter: usize, context: LogContext) -> bool {
    match filter {
        1 => context == LogContext::Server,
        2 => context == LogContext::Client,
        3 => context == LogContext::Studio,
        _ => true,
    }
}

fn shown(kind: usize, line: LogKind) -> bool {
    match kind {
        1 => line == LogKind::Print,
        2 => line == LogKind::Info,
        3 => line == LogKind::Warning,
        4 => line == LogKind::Error,
        _ => true,
    }
}

impl Output {
    fn toolbar(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        ui.horizontal(|ui| {
            ui.spacing_mut().interact_size.y = config::panel_metrics().output_control_height;
            egui::ComboBox::from_id_salt("output_kind")
                .selected_text(kinds()[self.kind])
                .show_ui(ui, |ui| {
                    for (i, k) in kinds().iter().enumerate() {
                        ui.selectable_value(&mut self.kind, i, *k);
                    }
                });
            egui::ComboBox::from_id_salt("output_context")
                .selected_text(contexts()[self.context])
                .show_ui(ui, |ui| {
                    for (index, context) in contexts().iter().enumerate() {
                        ui.selectable_value(&mut self.context, index, *context);
                    }
                });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let size = config::panel_metrics().output_button_size;
                let text = sentez_types::text::get;
                if !s.is_playing()
                    && icon_button(
                        ui,
                        "sparkles",
                        size,
                        &config::ui_text().assistant.fix_output,
                    )
                    .clicked()
                {
                    crate::panels::ask(
                        ui.ctx(),
                        s,
                        None,
                        &config::ui_text().assistant.analyze_output,
                    );
                }
                let options = icon_button(ui, "settings", size, text("studio_output.options"));
                let popup = ui.make_persistent_id("output_options");
                if options.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(popup));
                }
                egui::popup_below_widget(
                    ui,
                    popup,
                    &options,
                    egui::PopupCloseBehavior::CloseOnClickOutside,
                    |ui| {
                        ui.set_min_width(config::widget_metrics().popup_min_width);
                        ui.checkbox(&mut self.timestamps, text("studio_output.show_timestamp"));
                        ui.checkbox(&mut self.show_context, text("studio_output.show_context"));
                        ui.checkbox(
                            &mut s.clear_output_on_play,
                            text("studio_output.clear_on_play"),
                        );
                    },
                );
                if icon_button(ui, "trash", size, text("studio_output.clear_output")).clicked() {
                    s.log.clear();
                }
                ui.add(
                    TextEdit::singleline(&mut self.filter)
                        .hint_text(text("studio_output.filter"))
                        .desired_width(
                            ui.available_width()
                                .min(config::panel_metrics().output_search_width),
                        ),
                );
            });
        });
    }

    fn refresh(&mut self, s: &EditorSession) {
        let key = (
            s.log.generation(),
            self.kind,
            self.context,
            self.filter.to_lowercase(),
            self.timestamps,
            self.show_context,
        );
        if self.view_key.as_ref() == Some(&key) {
            return;
        }
        let font = FontId::monospace(config::theme().metrics.output_font_size);
        let mut text = LogText::default();
        self.links.clear();
        s.log.with_lines(|lines| {
            for line in lines
                .iter()
                .filter(|l| shown(key.1, l.kind))
                .filter(|l| context_shown(key.2, l.context))
                .filter(|l| key.3.is_empty() || l.text.to_lowercase().contains(&key.3))
            {
                text.push(line, &font, key.4, key.5);
                self.links
                    .push(crate::script_links::parse_location(&line.text));
            }
        });
        self.text = text;
        self.view_key = Some(key);
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        self.toolbar(ui, s);
        ui.add_space(config::panel_metrics().output_gap);
        self.refresh(s);
        let mut open_request = None;
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // A `&str` buffer can be selected and copied but not edited.
                let mut buffer = self.text.job.text.as_str();
                let mut layouter = |ui: &Ui, _: &str, width: f32| {
                    let mut job = self.text.job.clone();
                    job.wrap.max_width = width;
                    ui.fonts(|f| f.layout_job(job))
                };
                let output = TextEdit::multiline(&mut buffer)
                    .id_salt("output_text")
                    .frame(false)
                    .desired_rows(1)
                    .desired_width(f32::INFINITY)
                    .layouter(&mut layouter)
                    .show(ui);
                let link_at = |pos: egui::Pos2| {
                    let cursor = output.galley.cursor_from_pos(pos - output.galley_pos);
                    let row = self.text.row(cursor.ccursor.index)?;
                    self.links.get(row)?.clone()
                };
                let resp = &output.response;
                if let Some(pos) = resp.hover_pos() {
                    if link_at(pos).is_some() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                }
                if resp.clicked() {
                    open_request = resp.interact_pointer_pos().and_then(link_at);
                }
                let selected = output
                    .state
                    .cursor
                    .char_range()
                    .filter(|r| r.primary != r.secondary)
                    .map(|r: CCursorRange| {
                        let [a, b] = r.sorted();
                        buffer
                            .chars()
                            .skip(a.index)
                            .take(b.index - a.index)
                            .collect::<String>()
                    });
                let text = sentez_types::text::get;
                let chosen = popup_menu(resp, || {
                    vec![
                        MenuEntry::item("copy", text("studio_output.copy"), selected.is_some()),
                        MenuEntry::item("copy_all", text("studio_output.copy_all"), true),
                        MenuEntry::item("clear", text("studio_output.clear_output"), true),
                    ]
                });
                let copied = match chosen.as_deref() {
                    Some("copy") => selected.clone(),
                    Some("copy_all") => Some(buffer.to_owned()),
                    _ => None,
                };
                if let Some(copied) = copied {
                    ui.output_mut(|o| o.copied_text = copied);
                }
                let clear = chosen.as_deref() == Some("clear");
                if clear {
                    s.log.clear();
                }
            });
        if let Some((path, line)) = open_request {
            s.open_script_at(&path, line);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Key, Modifiers, RawInput};

    #[test]
    fn severity_and_context_filters_are_independent() {
        assert!(shown(4, LogKind::Error));
        assert!(!shown(4, LogKind::Warning));
        assert!(context_shown(1, LogContext::Server));
        assert!(!context_shown(1, LogContext::Client));
        assert!(context_shown(2, LogContext::Client));
        assert!(context_shown(3, LogContext::Studio));
        assert!(context_shown(0, LogContext::Server));
    }

    #[test]
    fn output_text_is_selected_and_copied_across_lines_and_stays_read_only() {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        let mut s = EditorSession::new();
        s.log.clear();
        s.log.push(LogKind::Print, "first line", 0.);
        s.log.push(LogKind::Error, "second line", 0.);
        let mut output = Output::default();
        let mut frame = |events: Vec<Event>| {
            let input = RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(600., 300.),
                )),
                events,
                modifiers: Modifiers::COMMAND,
                ..Default::default()
            };
            ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    output.show(ui, &mut s);
                });
            })
        };
        frame(Vec::new());
        let at = egui::pos2(30., 45.);
        for pressed in [true, false] {
            frame(vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]);
        }
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        frame(vec![key(Key::A)]);
        frame(vec![Event::Text("x".into()), key(Key::Backspace)]);
        frame(vec![key(Key::A)]);
        let copied = frame(vec![Event::Copy]).platform_output.copied_text;
        assert_eq!(copied, "first line\nsecond line");
    }
}

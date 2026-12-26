use crate::config;
use crate::ui::rgb;
use egui::{text::LayoutJob, FontId, TextFormat};
use sentez_luau::{LogContext, LogKind, LogLine};

/// Output rows as one selectable text.
#[derive(Default)]
pub struct LogText {
    pub job: LayoutJob,
    /// Character index at which each row starts.
    starts: Vec<usize>,
    chars: usize,
}

impl LogText {
    pub fn push(&mut self, line: &LogLine, font: &FontId, timestamp: bool, context: bool) {
        let c = &config::theme().colors;
        let format = |color: config::Rgb| TextFormat::simple(font.clone(), rgb(color));
        if !self.starts.is_empty() {
            self.append("\n", format(c.text));
        }
        self.starts.push(self.chars);
        if timestamp {
            let stamp = sentez_types::text::fill(
                "studio_output.timestamp",
                &[&format!("{:.3}", line.time)],
            );
            self.append(&stamp, format(c.output_time));
        }
        if context && line.context != LogContext::Studio {
            let name = sentez_types::text::get(if line.context == LogContext::Server {
                "studio_output.server"
            } else {
                "studio_output.client"
            });
            let prefix = sentez_types::text::fill("studio_output.context_prefix", &[&name]);
            self.append(&prefix, format(c.text));
        }
        let color = match line.kind {
            LogKind::Print => c.output_print,
            LogKind::Info => c.output_link,
            LogKind::Warning => c.output_warning,
            LogKind::Error => c.output_error,
        };
        self.append(&line.text, format(color));
    }

    fn append(&mut self, text: &str, format: TextFormat) {
        self.chars += text.chars().count();
        self.job.append(text, 0., format);
    }

    /// The row holding the character at `index`.
    pub fn row(&self, index: usize) -> Option<usize> {
        self.starts.partition_point(|&s| s <= index).checked_sub(1)
    }
}

#[test]
fn message_kinds_use_the_output_palette() {
    let c = &config::theme().colors;
    let font = FontId::monospace(config::theme().metrics.output_font_size);
    for (kind, color) in [
        (LogKind::Print, c.output_print),
        (LogKind::Info, c.output_link),
        (LogKind::Warning, c.output_warning),
        (LogKind::Error, c.output_error),
    ] {
        let mut log = LogText::default();
        let line = LogLine {
            kind,
            text: "sample".into(),
            time: 0.,
            context: LogContext::Studio,
        };
        log.push(&line, &font, false, false);
        assert_eq!(log.job.sections[0].format.color, rgb(color));
    }
}

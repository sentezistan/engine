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
            LogKind::Print => c.text,
            LogKind::Info => c.output_link,
            LogKind::Warning => c.warn,
            LogKind::Error => c.error,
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

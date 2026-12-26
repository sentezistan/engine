//! Structured Output text for script start reports and the host bridges (input, viewport, DOM events).
//! Wording comes from `data/config/engine/diagnostics.toml`.

use mlua::Error;
use serde::Deserialize;
use std::cell::RefCell;
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
pub struct StartText {
    pub summary: String,
    pub failures: String,
    pub failure_item: String,
    pub separator: String,
    pub compile: String,
    pub start: String,
    pub run: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BridgeText {
    pub input: String,
    pub viewport: String,
    pub cursor: String,
    pub events: String,
    pub first: String,
    pub repeated: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct DefaultsText {
    pub added: String,
    pub skipped: String,
    pub separator: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Config {
    pub repeat_log_every: u32,
    pub start: StartText,
    pub defaults: DefaultsText,
    pub bridge: BridgeText,
}

impl Config {
    pub fn configured() -> Result<Self, String> {
        Self::parse(include_str!("../../../data/config/engine/diagnostics.toml"))
    }

    pub fn parse(source: &str) -> Result<Self, String> {
        let config: Self = toml::from_str(source).map_err(|e| format!("diagnostics.toml: {e}"))?;
        if config.repeat_log_every == 0 {
            return Err("diagnostics.toml: repeat_log_every must be greater than zero".to_owned());
        }
        Ok(config)
    }
}

/// Which host-to-script bridge failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Bridge {
    Input,
    Viewport,
    Cursor,
    Events,
}

/// Replaces `{1}`, `{2}`... with `values`.
pub(crate) fn render(template: &str, values: &[&str]) -> String {
    values
        .iter()
        .enumerate()
        .fold(template.to_owned(), |text, (i, value)| {
            text.replace(&format!("{{{}}}", i + 1), value)
        })
}

pub(crate) struct Diagnostics {
    pub config: Config,
    seen: RefCell<HashMap<(Bridge, String), u32>>,
}

impl Diagnostics {
    pub fn new(config: Config) -> Self {
        Self {
            config,
            seen: RefCell::default(),
        }
    }

    fn label(&self, bridge: Bridge) -> &str {
        let text = &self.config.bridge;
        match bridge {
            Bridge::Input => &text.input,
            Bridge::Viewport => &text.viewport,
            Bridge::Cursor => &text.cursor,
            Bridge::Events => &text.events,
        }
    }

    /// The line to write for this failure, or `None` while it only repeats an earlier one.
    pub fn bridge_line(&self, bridge: Bridge, detail: &str, error: &Error) -> Option<String> {
        let message = crate::error_text::roblox_message(error);
        let count = {
            let mut seen = self.seen.borrow_mut();
            let count = seen.entry((bridge, message.clone())).or_insert(0);
            *count += 1;
            *count
        };
        let text = &self.config.bridge;
        let label = self.label(bridge);
        if count == 1 {
            return Some(render(&text.first, &[label, detail, &message]));
        }
        (count % self.config.repeat_log_every == 0).then(|| {
            render(
                &text.repeated,
                &[label, detail, &message, &count.to_string()],
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn diagnostics() -> Diagnostics {
        Diagnostics::new(Config::configured().unwrap())
    }

    #[test]
    fn shipped_text_parses() {
        assert!(Config::configured().is_ok());
        assert!(Config::parse("repeat_log_every = 0").is_err());
    }

    #[test]
    fn render_fills_positions_in_any_order() {
        assert_eq!(render("{2}-{1}-{2}", &["a", "b"]), "b-a-b");
    }

    #[test]
    fn a_repeating_failure_is_written_once_then_every_nth() {
        let d = diagnostics();
        let every = d.config.repeat_log_every;
        let error = Error::runtime("boom");
        let first = d
            .bridge_line(Bridge::Input, "Keyboard W Begin", &error)
            .unwrap();
        assert!(first.contains("Input bridge") && first.contains("Keyboard W Begin"));
        assert!(first.contains("boom"));
        let written = (2..=every * 2)
            .filter_map(|_| d.bridge_line(Bridge::Input, "Keyboard W End", &error))
            .collect::<Vec<_>>();
        assert_eq!(written.len(), 2);
        assert!(written[0].contains(&every.to_string()));
    }

    #[test]
    fn different_bridges_and_messages_are_counted_apart() {
        let d = diagnostics();
        let a = Error::runtime("a");
        let b = Error::runtime("b");
        assert!(d.bridge_line(Bridge::Input, "x", &a).is_some());
        assert!(d.bridge_line(Bridge::Viewport, "x", &a).is_some());
        assert!(d.bridge_line(Bridge::Input, "x", &b).is_some());
        assert!(d.bridge_line(Bridge::Input, "x", &a).is_none());
    }
}

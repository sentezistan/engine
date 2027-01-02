//! Estimate input size on the worker after provider-specific formatting.
use super::provider::{Provider, Request};
use crate::config;
use serde_json::{json, Value};

#[derive(Clone, Copy, Default)]
pub(super) struct Usage {
    pub system: usize,
    pub total: usize,
    pub removed_turns: usize,
    pub compacted: usize,
}

pub(super) fn tokens(bytes: usize) -> usize {
    bytes.div_ceil(config::assistant().bytes_per_token.max(1))
}

impl Usage {
    pub fn measure(bytes: usize, tools: usize, messages: &[Value]) -> Self {
        let system = messages
            .first()
            .filter(|m| m["role"] == "system")
            .and_then(|m| m["content"].as_str())
            .map_or(0, str::len);
        let mut text = bytes;
        let mut image_cost = 0;
        for part in messages
            .iter()
            .filter_map(|m| m["content"].as_array())
            .flatten()
        {
            let image = match part["type"].as_str() {
                Some("image_url") => part["image_url"]["url"].as_str(),
                Some("input_image") => part["image_url"].as_str(),
                Some("image") => part["source"]["data"].as_str(),
                _ => part["inlineData"]["data"].as_str(),
            };
            if let Some(data) = image {
                text = text.saturating_sub(data.len());
                image_cost += config::assistant().image_tokens;
            }
        }
        Self {
            system: tokens(system + tools),
            total: tokens(text) + image_cost,
            ..Default::default()
        }
    }
}

/// Keeps the current prompt and the most recent batch intact. Never alters local history.
pub(super) struct Window {
    pairs: usize,
    latest: usize,
    removed: usize,
    compacted: usize,
}

impl Window {
    pub fn new(messages: &[Value]) -> Self {
        let pairs = messages.len().saturating_sub(2) / 2;
        Self {
            pairs,
            latest: messages.len(),
            removed: 0,
            compacted: 0,
        }
    }

    pub fn protect_batch(&mut self, start: usize) {
        self.latest = start;
    }

    pub fn request(
        &mut self,
        provider: &Provider,
        messages: &mut Vec<Value>,
        native: Option<bool>,
    ) -> Result<Request, String> {
        let t = &config::ui_text().assistant;
        loop {
            let failure = match provider.with_tools(messages, native) {
                Ok(mut request) if request.usage.total <= config::assistant().context_tokens => {
                    request.usage.removed_turns = self.removed;
                    request.usage.compacted = self.compacted;
                    return Ok(request);
                }
                Ok(_) => &t.context_full,
                Err(error) if error == t.too_large => &t.too_large,
                Err(error) => return Err(error),
            };
            if !self.shrink(messages) {
                return Err(failure.clone());
            }
        }
    }

    fn shrink(&mut self, messages: &mut Vec<Value>) -> bool {
        if self.pairs > 0 {
            messages.drain(1..=2);
            self.pairs -= 1;
            self.latest -= 2;
            self.removed += 1;
            return true;
        }
        // Keep the system guide, current request, function IDs and matching result envelopes.
        if self.latest <= 2 {
            return false;
        }
        for msg in &mut messages[2..self.latest] {
            if compact_result(msg) {
                self.compacted += 1;
                return true;
            }
        }
        false
    }
}

fn compact_result(message: &mut Value) -> bool {
    let marker = json!({"toolResult":{"omitted":true}});
    let mut count = 0;
    let mut replace = |slot: &mut Value| {
        if slot
            .as_str()
            .is_some_and(|s| s.len() > config::assistant().compact_result_bytes)
        {
            *slot = Value::String(marker.to_string());
            count += 1;
        }
    };
    if message["role"] == "tool" {
        replace(&mut message["content"]);
    } else if message["type"] == "function_call_output" {
        replace(&mut message["output"]);
    } else if message["role"] == "user" {
        if let Some(parts) = message["content"].as_array_mut() {
            for part in parts {
                if part["type"] == "tool_result" {
                    replace(&mut part["content"]);
                } else if part.get("functionResponse").is_some() {
                    let result = &mut part["functionResponse"]["response"];
                    if result.to_string().len() > config::assistant().compact_result_bytes {
                        *result = marker.clone();
                        return true;
                    }
                }
            }
        } else if message["content"].as_str().is_some_and(|s| {
            s.len() > config::assistant().compact_result_bytes
                && serde_json::from_str::<Value>(s).is_ok_and(|v| v.get("toolResult").is_some())
        }) {
            replace(&mut message["content"]);
        }
    }
    count > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pressure_removes_complete_pairs_then_old_payloads_only() {
        let mut messages = vec![
            json!({"role":"system","content":"guide"}),
            json!({"role":"user","content":"old"}),
            json!({"role":"assistant","content":"answer"}),
            json!({"role":"user","content":"current"}),
        ];
        let mut window = Window::new(&messages);
        let large = "a".repeat(config::assistant().compact_result_bytes + 1);
        let result = json!({"role":"tool","tool_call_id":"a","content":large});
        messages.push(json!({"role":"assistant","tool_calls":[{"id":"a"}]}));
        messages.push(result.clone());
        window.protect_batch(messages.len());
        messages.push(json!({"role":"assistant","tool_calls":[{"id":"b"}]}));
        messages.push(json!({"role":"tool","tool_call_id":"b","content":large}));
        assert!(window.shrink(&mut messages));
        assert_eq!(messages[1]["content"], "current");
        assert_eq!(messages[3], result);
        assert!(window.shrink(&mut messages));
        assert_eq!(messages[3]["tool_call_id"], "a");
        assert_eq!(messages[5]["content"], large);
        assert!(!window.shrink(&mut messages));
    }
    #[test]
    fn image_estimate_excludes_base64_bytes() {
        let image = "a".repeat(12000);
        let messages =
            [json!({"role":"user","content":[{"type":"image","source":{"data":image}}]})];
        assert_eq!(
            Usage::measure(image.len() + 30, 0, &messages).total,
            config::assistant().image_tokens + tokens(30)
        );
    }
}

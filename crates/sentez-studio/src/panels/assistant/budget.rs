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
            let limits = config::assistant();
            let (failure, mut excess) = match provider.with_tools(messages, native) {
                Ok(mut request) if request.usage.total <= config::assistant().context_tokens => {
                    request.usage.removed_turns = self.removed;
                    request.usage.compacted = self.compacted;
                    return Ok(request);
                }
                Ok(request) => (
                    &t.context_full,
                    (request.usage.total - limits.context_tokens) * limits.bytes_per_token,
                ),
                Err(error) if error == t.too_large => (&t.too_large, 1),
                Err(error) => return Err(error),
            };
            // Avoid repeatedly re-encoding image attachments for every expired turn.
            let Some(first) = self.shrink(messages) else {
                return Err(failure.clone());
            };
            excess = excess.saturating_sub(first);
            while excess > 0 {
                let Some(reclaimed) = self.shrink(messages) else {
                    break;
                };
                excess = excess.saturating_sub(reclaimed);
            }
        }
    }

    fn shrink(&mut self, messages: &mut Vec<Value>) -> Option<usize> {
        if self.pairs > 0 {
            let removed = messages
                .drain(1..=2)
                .filter_map(|turn| turn["content"].as_str().map(str::len))
                .sum();
            self.pairs -= 1;
            self.latest -= 2;
            self.removed += 1;
            return Some(removed);
        }
        // Keep the system guide, current request, function IDs and matching result envelopes.
        if self.latest <= 2 {
            return None;
        }
        for msg in &mut messages[2..self.latest] {
            if let Some(saved) = compact_result(msg) {
                self.compacted += 1;
                return Some(saved);
            }
        }
        None
    }
}

fn compact_result(message: &mut Value) -> Option<usize> {
    let threshold = config::assistant().compact_result_bytes;
    let marker = || json!({"toolResult":{"omitted":true}});
    let replace = |slot: &mut Value| {
        let original = slot.as_str()?.len();
        if original <= threshold {
            return None;
        }
        let replacement = marker().to_string();
        let saved = original.saturating_sub(replacement.len());
        *slot = Value::String(replacement);
        Some(saved)
    };
    if message["role"] == "tool" {
        return replace(&mut message["content"]);
    }
    if message["type"] == "function_call_output" {
        return replace(&mut message["output"]);
    }
    if message["role"] != "user" {
        return None;
    }
    if let Some(parts) = message["content"].as_array_mut() {
        for part in parts {
            if part["type"] == "tool_result" {
                if let Some(saved) = replace(&mut part["content"]) {
                    return Some(saved);
                }
            } else if part.get("functionResponse").is_some() {
                let result = &mut part["functionResponse"]["response"];
                let size = result.to_string().len();
                if size > threshold {
                    *result = marker();
                    return Some(size.saturating_sub(result.to_string().len()));
                }
            }
        }
    } else if message["content"].as_str().is_some_and(|s| {
        s.len() > threshold
            && serde_json::from_str::<Value>(s).is_ok_and(|v| v.get("toolResult").is_some())
    }) {
        return replace(&mut message["content"]);
    }
    None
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
        assert!(window.shrink(&mut messages).is_some());
        assert_eq!(messages[1]["content"], "current");
        assert_eq!(messages[3], result);
        assert!(window.shrink(&mut messages).is_some());
        assert_eq!(messages[3]["tool_call_id"], "a");
        assert_eq!(messages[5]["content"], large);
        assert!(window.shrink(&mut messages).is_none());
    }
    #[test]
    fn provider_budget_drops_history_but_preserves_the_current_task() {
        let provider = Provider {
            base: "https://example.org/v1".into(),
            model: "test".into(),
            ..Default::default()
        };
        let m = config::assistant();
        let large = "x".repeat(m.context_tokens * m.bytes_per_token);
        let mut messages = vec![
            json!({"role":"system","content":"guide"}),
            json!({"role":"user","content":"old"}),
            json!({"role":"assistant","content":large}),
            json!({"role":"user","content":"current"}),
        ];
        let mut window = Window::new(&messages);
        let request = window.request(&provider, &mut messages, None).unwrap();
        assert_eq!(request.usage.removed_turns, 1);
        assert_eq!(messages.len(), 2);
        assert_eq!(messages[1]["content"], "current");
        messages[1]["content"] = json!(large);
        assert!(window.request(&provider, &mut messages, None).is_err());
        assert_eq!(messages[1]["content"], large);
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

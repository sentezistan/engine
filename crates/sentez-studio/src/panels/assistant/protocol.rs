//! Provider-specific wire formats. The editor always exchanges role/content messages.
use super::native::Reply;
use crate::config;
use serde_json::{json, Value};
use std::io::BufRead;

pub(super) use crate::config::AssistantProtocol as Protocol;
impl Protocol {
    pub const ALL: &'static [Self] = &[Self::Chat, Self::Responses, Self::Anthropic, Self::Gemini];
    pub fn url(self, base: &str, model: &str, stream: bool) -> Option<String> {
        let root = base.strip_suffix("/chat/completions")?;
        Some(match self {
            Self::Chat => base.to_owned(),
            Self::Responses => format!("{root}/responses"),
            Self::Anthropic => format!("{root}/messages"),
            Self::Gemini => {
                let model = model
                    .strip_prefix(config::assistant().model_prefix.trim_start_matches('/'))
                    .unwrap_or(model);
                if model.is_empty()
                    || !model
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
                {
                    return None;
                }
                let call = if stream {
                    ":streamGenerateContent?alt=sse"
                } else {
                    ":generateContent"
                };
                format!("{root}{}{model}{call}", config::assistant().model_prefix)
            }
        })
    }
    pub fn body(self, model: &str, messages: &[Value], stream: bool) -> Value {
        let system = messages
            .iter()
            .filter(|m| m["role"] == "system")
            .filter_map(|m| m["content"].as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let turns = messages.iter().filter(|m| m["role"] != "system");
        match self {
            Self::Chat => json!({"model":model,"messages":messages,"stream":stream}),
            Self::Responses => {
                json!({"model":model,"instructions":system,"input":turns.collect::<Vec<_>>(),"stream":stream,"store":false})
            }
            Self::Anthropic => {
                json!({"model":model,"system":system,"messages":turns.collect::<Vec<_>>(),"stream":stream,"max_tokens":config::assistant().max_tokens})
            }
            Self::Gemini => {
                let contents = turns
                    .map(|m| {
                        let role = if m["role"] == "assistant" {
                            "model"
                        } else {
                            "user"
                        };
                        if m["content"].is_array() {
                            json!({"role":role,"parts":m["content"]})
                        } else {
                            json!({"role":role,"parts":[{"text":m["content"]}]})
                        }
                    })
                    .collect::<Vec<_>>();
                let mut body = json!({"contents":contents});
                if !system.is_empty() {
                    body["systemInstruction"] = json!({"parts":[{"text":system}]});
                }
                body
            }
        }
    }
    pub fn read(
        self,
        input: &mut dyn BufRead,
        stream: bool,
        mut emit: impl FnMut(String),
    ) -> Option<Reply> {
        if self == Self::Chat {
            return super::stream::read(input, emit);
        }
        if !stream {
            return self
                .decode(&serde_json::from_reader(input).ok()?)
                .map(Reply::Text);
        }
        let mut output = String::new();
        let mut done = false;
        for line in std::io::BufRead::lines(input) {
            let line = line.ok()?;
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            if data.trim() == "[DONE]" {
                break;
            }
            let packet: Value = serde_json::from_str(data).ok()?;
            if packet.get("error").is_some_and(|v| !v.is_null()) {
                return None;
            }
            let kind = packet["type"].as_str().unwrap_or_default();
            let chunk = match self {
                Self::Responses => match kind {
                    "response.completed" => {
                        done = packet["response"]["status"] == "completed";
                        None
                    }
                    "response.incomplete" | "response.failed" | "error" => return None,
                    "response.output_text.delta" => packet["delta"].as_str().map(str::to_owned),
                    _ => None,
                },
                Self::Anthropic => match kind {
                    "message_delta" => {
                        if let Some(reason) = packet["delta"]["stop_reason"].as_str() {
                            if !matches!(reason, "end_turn" | "stop_sequence") {
                                return None;
                            }
                        }
                        None
                    }
                    "message_stop" => {
                        done = true;
                        None
                    }
                    "content_block_delta" => packet["delta"]["text"].as_str().map(str::to_owned),
                    "error" => return None,
                    _ => None,
                },
                Self::Gemini => {
                    let candidate = &packet["candidates"][0];
                    if let Some(reason) = candidate["finishReason"].as_str() {
                        if reason != "STOP" {
                            return None;
                        }
                        done = true
                    }
                    parts(&candidate["content"]["parts"])
                }
                Self::Chat => unreachable!(),
            };
            if let Some(text) = chunk {
                output.push_str(&text);
                emit(text);
            }
        }
        (done && !output.trim().is_empty()).then_some(Reply::Text(output))
    }
    fn decode(self, data: &Value) -> Option<String> {
        match self {
            Self::Responses if data["status"] == "completed" => {
                let text = data["output"]
                    .as_array()?
                    .iter()
                    .filter(|m| m["type"] == "message")
                    .filter_map(|m| parts(&m["content"]))
                    .collect::<String>();
                (!text.trim().is_empty()).then_some(text)
            }
            Self::Anthropic
                if matches!(
                    data["stop_reason"].as_str(),
                    Some("end_turn" | "stop_sequence")
                ) =>
            {
                parts(&data["content"])
            }
            Self::Gemini if data["candidates"][0]["finishReason"] == "STOP" => {
                parts(&data["candidates"][0]["content"]["parts"])
            }
            _ => None,
        }
    }
}
fn parts(items: &Value) -> Option<String> {
    let text = items
        .as_array()?
        .iter()
        .filter(|p| p["thought"] != true)
        .filter_map(|p| p["text"].as_str())
        .collect::<String>();
    (!text.is_empty()).then_some(text)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_payloads_keep_system_instructions_separate() {
        let messages = [
            json!({"role":"system","content":"guide"}),
            json!({"role":"user","content":"prompt"}),
        ];
        let a = Protocol::Anthropic.body("id", &messages, true);
        assert_eq!(a["system"], "guide");
        assert_eq!(a["messages"].as_array().unwrap().len(), 1);
        let g = Protocol::Gemini.body("id", &messages, false);
        assert_eq!(g["contents"][0]["parts"][0]["text"], "prompt");
        assert_eq!(g["systemInstruction"]["parts"][0]["text"], "guide");
        let r = Protocol::Responses.body("id", &messages, false);
        assert_eq!(r["store"], false);
        assert_eq!(r["instructions"], "guide");
    }
    #[test]
    fn complete_events_required_for_native_streams() {
        for (protocol, chunk, finish) in [
            (
                Protocol::Responses,
                json!({"type":"response.output_text.delta","delta":"Hello"}),
                json!({"type":"response.completed","response":{"status":"completed"}}),
            ),
            (
                Protocol::Anthropic,
                json!({"type":"content_block_delta","delta":{"text":"Hello"}}),
                json!({"type":"message_stop"}),
            ),
            (
                Protocol::Gemini,
                json!({"candidates":[{"content":{"parts":[{"text":"Hello"}]}}]}),
                json!({"candidates":[{"finishReason":"STOP"}]}),
            ),
        ] {
            let partial = format!("data: {chunk}\n\n");
            assert!(protocol
                .read(&mut partial.as_bytes(), true, |_| {})
                .is_none());
            let full = format!("{partial}data: {finish}\n\n");
            assert_eq!(
                protocol
                    .read(&mut full.as_bytes(), true, |_| {})
                    .and_then(Reply::into_text)
                    .as_deref(),
                Some("Hello")
            );
        }
    }
}

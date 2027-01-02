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
    pub(super) fn read(
        self,
        input: &mut dyn BufRead,
        stream: bool,
        emit: impl FnMut(String),
    ) -> Option<Reply> {
        if self == Self::Chat {
            return super::stream::read(input, emit);
        }
        if stream {
            return super::native_stream::read(self, input, emit);
        }
        self.decode(&serde_json::from_reader(input).ok()?)
    }

    fn decode(self, data: &Value) -> Option<Reply> {
        if !data["error"].is_null() {
            return None;
        }
        let (items, text) = match self {
            Self::Responses if data["status"] == "completed" => {
                let items = data["output"].as_array()?;
                (items, super::native_stream::response_text(items))
            }
            Self::Anthropic => {
                let items = data["content"].as_array()?;
                let tools = items.iter().any(|item| item["type"] == "tool_use");
                match data["stop_reason"].as_str() {
                    Some("end_turn" | "stop_sequence") if !tools => {}
                    Some("tool_use") if tools => {}
                    _ => return None,
                }
                (items, parts(&data["content"]).unwrap_or_default())
            }
            Self::Gemini if data["candidates"][0]["finishReason"] == "STOP" => {
                let items = &data["candidates"][0]["content"]["parts"];
                (items.as_array()?, parts(items).unwrap_or_default())
            }
            _ => return None,
        };
        super::function_calls::decode(self, items, &text)
    }
}
pub(super) fn parts(items: &Value) -> Option<String> {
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

//! Only complete provider events may yield tools. Arguments never enter the chat preview.
use super::{
    function_calls,
    native::Reply,
    protocol::{parts, Protocol},
};
use serde_json::Value;
use std::io::BufRead;

#[derive(Default)]
struct ToolBlock {
    pending: Option<(u64, Value, String)>,
    stop_for_tools: bool,
}

impl ToolBlock {
    fn accept(&mut self, packet: &Value, blocks: &mut Vec<Value>) -> Option<()> {
        match packet["type"].as_str()? {
            "content_block_start" if packet["content_block"]["type"] == "tool_use" => {
                if self.pending.is_some() {
                    return None;
                }
                self.pending = Some((
                    packet["index"].as_u64()?,
                    packet["content_block"].clone(),
                    String::new(),
                ));
            }
            "content_block_delta" if packet["delta"]["type"] == "input_json_delta" => {
                let (index, _, json) = self.pending.as_mut()?;
                if packet["index"] != *index {
                    return None;
                }
                json.push_str(packet["delta"]["partial_json"].as_str()?);
            }
            "content_block_stop" if self.pending.is_some() => {
                let (index, mut block, json) = self.pending.take()?;
                if packet["index"] != index {
                    return None;
                }
                if !json.is_empty() {
                    block["input"] = serde_json::from_str(&json).ok()?;
                }
                blocks.push(block);
            }
            "message_delta" => match packet["delta"]["stop_reason"].as_str() {
                Some("tool_use") => self.stop_for_tools = true,
                Some("end_turn" | "stop_sequence") | None => {}
                _ => return None,
            },
            "message_stop"
                if self.pending.is_some() || self.stop_for_tools == blocks.is_empty() =>
            {
                return None
            }
            _ => {}
        }
        Some(())
    }
}

pub(super) fn read(
    protocol: Protocol,
    input: &mut dyn BufRead,
    mut emit: impl FnMut(String),
) -> Option<Reply> {
    let mut text = String::new();
    let mut done = false;
    let mut blocks = Vec::new();
    let mut anthropic = ToolBlock::default();
    for line in BufRead::lines(input) {
        let line = line.ok()?;
        let Some(data) = line.strip_prefix("data:") else {
            continue;
        };
        if data.trim() == "[DONE]" {
            break;
        }
        let packet: Value = serde_json::from_str(data).ok()?;
        if !packet["error"].is_null() || done {
            return None;
        }
        let kind = packet["type"].as_str().unwrap_or_default();
        let chunk = match protocol {
            Protocol::Responses => match kind {
                "response.completed" => {
                    let response = &packet["response"];
                    if response["status"] != "completed" {
                        return None;
                    }
                    if let Some(items) = response["output"].as_array() {
                        blocks.extend(items.iter().cloned());
                        if text.is_empty() {
                            text = response_text(items);
                        }
                    }
                    done = true;
                    None
                }
                "response.incomplete" | "response.failed" | "error" => return None,
                "response.output_text.delta" => packet["delta"].as_str().map(str::to_owned),
                _ => None,
            },
            Protocol::Anthropic => {
                anthropic.accept(&packet, &mut blocks)?;
                done = kind == "message_stop";
                if kind == "error" {
                    return None;
                }
                packet["delta"]["text"].as_str().map(str::to_owned)
            }
            Protocol::Gemini => {
                let candidate = &packet["candidates"][0];
                if let Some(reason) = candidate["finishReason"].as_str() {
                    if reason != "STOP" {
                        return None;
                    }
                    done = true;
                }
                let items = &candidate["content"]["parts"];
                if let Some(items) = items.as_array() {
                    blocks.extend(
                        items
                            .iter()
                            .filter(|p| p.get("functionCall").is_some())
                            .cloned(),
                    );
                }
                parts(items)
            }
            Protocol::Chat => unreachable!(),
        };
        if let Some(chunk) = chunk {
            text.push_str(&chunk);
            emit(chunk);
        }
    }
    if !done {
        return None;
    }
    function_calls::decode(protocol, &blocks, &text)
}

pub(super) fn response_text(items: &[Value]) -> String {
    items
        .iter()
        .filter(|m| m["type"] == "message")
        .filter_map(|m| parts(&m["content"]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn buffered_and_streamed_calls_match_and_require_completion() {
        let args = json!({"index":1});
        let responses = json!({"status":"completed","output":[{"type":"function_call","call_id":"a","name":"read_script","arguments":args.to_string()}]});
        let gemini = json!({"candidates":[{"finishReason":"STOP","content":{"parts":[{"functionCall":{"name":"read_script","args":args}}]}}]});
        for (protocol, body, event) in [
            (
                Protocol::Responses,
                responses.clone(),
                json!({"type":"response.completed","response":responses}),
            ),
            (Protocol::Gemini, gemini.clone(), gemini),
        ] {
            let raw = body.to_string();
            let events = format!("data: {event}\n\n");
            let Some(Reply::Calls(buffered)) =
                protocol.read(&mut raw.as_bytes(), false, |_| panic!())
            else {
                panic!("expected calls")
            };
            let Some(Reply::Calls(streamed)) =
                protocol.read(&mut events.as_bytes(), true, |_| panic!())
            else {
                panic!("expected calls")
            };
            assert_eq!(buffered.message, streamed.message);
        }
    }

    #[test]
    fn anthropic_requires_complete_arguments_and_stop() {
        let packets = [
            json!({"type":"content_block_start","index":0,"content_block":{"type":"tool_use","name":"read_script","id":"a","input":{}}}),
            json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"{\"index\":"}}),
            json!({"type":"content_block_delta","index":0,"delta":{"type":"input_json_delta","partial_json":"1}"}}),
            json!({"type":"content_block_stop","index":0}),
            json!({"type":"message_delta","delta":{"stop_reason":"tool_use"}}),
            json!({"type":"message_stop"}),
        ];
        let mut stream = String::new();
        for packet in packets {
            assert!(read(Protocol::Anthropic, &mut stream.as_bytes(), |_| panic!()).is_none());
            stream.push_str(&format!("data: {packet}\n\n"));
        }
        assert!(matches!(
            read(Protocol::Anthropic, &mut stream.as_bytes(), |_| panic!()),
            Some(Reply::Calls(_))
        ));
    }
}

//! Parse SSE incrementally. A truncated stream must never reach the edit parser.
use super::native::{Fragments, Reply};
use serde_json::Value;
use std::io::BufRead;

pub(super) fn read(input: impl BufRead, mut emit: impl FnMut(String)) -> Option<Reply> {
    let mut output = String::new();
    let mut plain = String::new();
    let mut streaming = false;
    let mut fragments = Fragments::default();
    let mut finish = None;
    let mut done = false;
    for line in input.lines() {
        let line = line.ok()?;
        if line.is_empty() || line.starts_with(':') || line.starts_with("event:") {
            continue;
        }
        let Some(data) = line.strip_prefix("data:") else {
            if streaming {
                return None;
            }
            plain.push_str(&line);
            continue;
        };
        if !plain.trim().is_empty() {
            return None;
        }
        streaming = true;
        if done {
            return None;
        }
        if data.trim() == "[DONE]" {
            done = true;
            continue;
        }
        let packet: Value = serde_json::from_str(data).ok()?;
        if packet.get("error").is_some() {
            return None;
        }
        let choice = &packet["choices"][0];
        if choice.is_null() {
            continue;
        }
        if finish.is_some() {
            return None;
        }
        if let Some(reason) = choice["finish_reason"].as_str() {
            finish = Some(match reason {
                "stop" => false,
                "tool_calls" => true,
                _ => return None,
            });
        }
        let calls = &choice["delta"]["tool_calls"];
        if !calls.is_null() {
            fragments.append(calls)?;
        }
        if let Some(chunk) = choice["delta"]["content"]
            .as_str()
            .filter(|s| !s.is_empty())
        {
            output.push_str(chunk);
            emit(chunk.to_owned());
        }
    }
    if !streaming {
        return super::provider::decode(plain.as_bytes());
    }
    if finish == Some(true) {
        return fragments.finish(&output);
    }
    ((done || finish.is_some()) && fragments.is_empty() && !output.trim().is_empty())
        .then_some(Reply::Text(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::assistant::tools::{Command, Tool};
    use serde_json::json;

    fn packet(delta: Value, reason: Value) -> String {
        let choice = json!({"delta":delta,"finish_reason":reason});
        format!("data: {}\n\n", json!({"choices":[choice]}))
    }

    #[test]
    fn interleaved_fragments_require_explicit_completion_and_keep_call_ids() {
        let first = packet(
            json!({"tool_calls":[
                {"index":1,"id":"second","type":"function","function":{"name":"read_script","arguments":"{\"index\":"}},
                {"index":0,"id":"first","type":"function","function":{"name":"api","arguments":"{\"classes\":"}}
            ]}),
            Value::Null,
        );
        let rest = packet(
            json!({"tool_calls":[
                {"index":0,"function":{"arguments":"[]}"}},
                {"index":1,"function":{"arguments":"2}"}}
            ]}),
            Value::Null,
        );
        let partial = first + &rest;
        for end in [
            "data: [DONE]\n".to_string(),
            packet(json!({}), json!("stop")),
            packet(json!({}), json!("length")),
        ] {
            assert!(read(format!("{partial}{end}").as_bytes(), |_| panic!()).is_none());
        }
        let full = partial + &packet(json!({}), json!("tool_calls")) + "data: [DONE]\n";
        let Some(Reply::Calls(batch)) = read(full.as_bytes(), |_| panic!()) else {
            panic!("expected function calls")
        };
        assert_eq!(batch.calls[0].0, "first");
        assert!(matches!(
            batch.calls[1].1,
            Command::Editor(Tool::ReadScript { index: 2 })
        ));
        assert_eq!(batch.message["tool_calls"][1]["id"], "second");
        assert!(batch.message["tool_calls"][1].get("index").is_none());
    }
}

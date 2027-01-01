//! Parse SSE incrementally. A truncated stream must never reach the edit parser.
use serde_json::Value;
use std::io::BufRead;

pub(super) fn read(input: impl BufRead, mut emit: impl FnMut(String)) -> Option<String> {
    let mut output = String::new();
    let mut plain = String::new();
    let mut streaming = false;
    let mut complete = false;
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
        streaming = true;
        if done {
            return None;
        }
        if data.trim() == "[DONE]" {
            complete = true;
            done = true;
            continue;
        }
        let packet: Value = serde_json::from_str(data).ok()?;
        if packet.get("error").is_some() {
            return None;
        }
        let choice = &packet["choices"][0];
        if let Some(reason) = choice["finish_reason"].as_str() {
            if reason != "stop" {
                return None;
            }
            complete = true;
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
    (complete && !output.trim().is_empty()).then_some(output)
}

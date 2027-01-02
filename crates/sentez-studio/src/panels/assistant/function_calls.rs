//! Convert provider-native function blocks to validated calls and back to task-local turns.
use super::{
    native::{self, Batch, Reply},
    protocol::Protocol,
};
use serde_json::{json, Value};

fn gemini_schema(schema: &mut Value) {
    if let Some(object) = schema.as_object_mut() {
        object.remove("additionalProperties");
        if let Some(children) = object.get_mut("properties").and_then(Value::as_object_mut) {
            for child in children.values_mut() {
                gemini_schema(child);
            }
        }
        if let Some(child) = object.get_mut("items") {
            gemini_schema(child);
        }
    }
}

pub(super) fn install(body: &mut Value, protocol: Protocol, agent: bool) {
    let tools = native::definitions(agent);
    if protocol == Protocol::Chat {
        body["tools"] = tools;
        return;
    }
    let mut adapted = Vec::new();
    for tool in tools.as_array().into_iter().flatten() {
        let function = &tool["function"];
        let name = &function["name"];
        let params = &function["parameters"];
        adapted.push(match protocol {
            Protocol::Responses => {
                json!({"type":"function","name":name,"parameters":params,"strict":false})
            }
            Protocol::Anthropic => json!({"name":name,"input_schema":params}),
            Protocol::Gemini => {
                let mut decl = json!({"name":name});
                if params["properties"]
                    .as_object()
                    .is_some_and(|p| !p.is_empty())
                {
                    decl["parameters"] = params.clone();
                    gemini_schema(&mut decl["parameters"]);
                }
                decl
            }
            Protocol::Chat => unreachable!(),
        });
    }
    body["tools"] = if protocol == Protocol::Gemini {
        json!([{"functionDeclarations":adapted}])
    } else {
        Value::Array(adapted)
    };
    if protocol == Protocol::Responses {
        body["include"] = json!(["reasoning.encrypted_content"]);
    }
}

pub(super) fn decode(protocol: Protocol, blocks: &[Value], text: &str) -> Option<Reply> {
    let mut calls = Vec::new();
    let mut replay = Vec::new();
    for block in blocks {
        let (id, name, args) = match protocol {
            Protocol::Responses => {
                match block["type"].as_str()? {
                    "reasoning" => {
                        if block["encrypted_content"].is_string() {
                            replay.push(json!({"type":"reasoning","summary":block["summary"],"encrypted_content":block["encrypted_content"]}));
                        }
                        continue;
                    }
                    "function_call" => {}
                    _ => continue,
                }
                if block["status"].as_str().is_some_and(|s| s != "completed") {
                    return None;
                }
                let id = block["call_id"].as_str()?;
                let name = block["name"].as_str()?;
                let args = block["arguments"].as_str()?;
                replay.push(
                    json!({"type":"function_call","name":name,"call_id":id,"arguments":args}),
                );
                (id.to_owned(), name, args.to_owned())
            }
            Protocol::Anthropic => {
                if block["type"] != "tool_use" {
                    continue;
                }
                let id = block["id"].as_str()?;
                let name = block["name"].as_str()?;
                let input = block.get("input")?;
                replay.push(json!({"type":"tool_use","name":name,"id":id,"input":input}));
                (id.to_owned(), name, input.to_string())
            }
            Protocol::Gemini => {
                let Some(call) = block.get("functionCall") else {
                    continue;
                };
                let name = call["name"].as_str()?;
                let args = call.get("args").cloned().unwrap_or_else(|| json!({}));
                let id = call["id"]
                    .as_str()
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("call_{}", calls.len()));
                let mut part = json!({"functionCall":{"name":name,"args":args}});
                if call["id"].is_string() {
                    part["functionCall"]["id"] = call["id"].clone();
                }
                if block["thoughtSignature"].is_string() {
                    part["thoughtSignature"] = block["thoughtSignature"].clone();
                }
                replay.push(part);
                (id, name, args.to_string())
            }
            Protocol::Chat => return None,
        };
        calls.push(json!({"id":id,"type":"function","function":{"name":name,"arguments":args}}));
    }
    if calls.is_empty() {
        return (!text.trim().is_empty()).then(|| Reply::Text(text.to_owned()));
    }
    let mut batch = Batch::parse(text, &calls)?;
    batch.message = Value::Array(replay);
    Some(Reply::Calls(batch))
}

pub(super) fn follow_up(
    protocol: Protocol,
    messages: &mut Vec<Value>,
    message: Value,
    results: Vec<(String, Value)>,
) {
    match protocol {
        Protocol::Chat => {
            messages.push(message);
            for (id, output) in results {
                messages
                    .push(json!({"role":"tool","tool_call_id":id,"content":output.to_string()}));
            }
        }
        Protocol::Responses => {
            if let Value::Array(items) = message {
                messages.extend(items);
            }
            for (id, output) in results {
                messages.push(
                    json!({"type":"function_call_output","call_id":id,"output":output.to_string()}),
                );
            }
        }
        Protocol::Anthropic | Protocol::Gemini => {
            let mut answers = Vec::new();
            for (index, (id, output)) in results.into_iter().enumerate() {
                if protocol == Protocol::Anthropic {
                    answers.push(json!({"type":"tool_result","tool_use_id":id,"content":output.to_string(),"is_error":!output["toolResult"]["error"].is_null()}));
                } else {
                    let call = &message[index]["functionCall"];
                    let mut part =
                        json!({"functionResponse":{"name":call["name"],"response":output}});
                    if call["id"].is_string() {
                        part["functionResponse"]["id"] = call["id"].clone();
                    }
                    answers.push(part);
                }
            }
            messages.push(json!({"role":"assistant","content":message}));
            messages.push(json!({"role":"user","content":answers}));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schemas_and_tool_outputs_use_the_same_provider_dialect() {
        for (protocol, block) in [
            (
                Protocol::Responses,
                json!({"type":"function_call","call_id":"a","name":"play","arguments":"{}"}),
            ),
            (
                Protocol::Anthropic,
                json!({"type":"tool_use","id":"a","name":"play","input":{}}),
            ),
            (
                Protocol::Gemini,
                json!({"functionCall":{"name":"play","id":"a","args":{}},"thoughtSignature":"opaque"}),
            ),
        ] {
            let Some(Reply::Calls(batch)) = decode(protocol, &[block], "") else {
                panic!("invalid batch")
            };
            assert_eq!(batch.calls[0].0, "a");
            let mut messages = Vec::new();
            follow_up(
                protocol,
                &mut messages,
                batch.message,
                vec![("a".into(), json!({"toolResult":{"error":"declined"}}))],
            );
            let mut body = protocol.body("demo", &messages, true);
            install(&mut body, protocol, true);
            match protocol {
                Protocol::Responses => {
                    assert_eq!(body["tools"][0]["name"], "api");
                    assert_eq!(body["input"][1]["call_id"], "a");
                }
                Protocol::Anthropic => {
                    assert_eq!(body["tools"][0]["input_schema"]["type"], "object");
                    assert_eq!(body["messages"][1]["content"][0]["tool_use_id"], "a");
                }
                Protocol::Gemini => {
                    assert_eq!(body["tools"][0]["functionDeclarations"][0]["name"], "api");
                    assert_eq!(
                        body["contents"][0]["parts"][0]["thoughtSignature"],
                        "opaque"
                    );
                    assert_eq!(
                        body["contents"][1]["parts"][0]["functionResponse"]["id"],
                        "a"
                    );
                }
                _ => unreachable!(),
            }
        }
    }
}

//! Provider function calls use the same closed set of tools as JSON prompts.
use super::tools::Command;
use crate::config;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

pub(super) enum Reply {
    Text(String),
    Calls(Batch),
}

impl Reply {
    pub fn into_text(self) -> Option<String> {
        match self {
            Self::Text(text) => Some(text),
            Self::Calls(_) => None,
        }
    }
}

pub(super) fn definitions(agent: bool) -> Value {
    let index = json!({"type":"integer","minimum":0});
    let names = json!({"type":"array","items":{"type":"string"}});
    let query = json!({"type":"string"});
    let mut functions = vec![
        ("api", json!({"classes":names,"members":names})),
        (
            "inspect_instance",
            json!({"index":index,"properties":names}),
        ),
        ("read_script", json!({"index":index})),
        ("search_instances", json!({"query":query})),
        ("search_scripts", json!({"query":query})),
    ];
    functions.push((
        "ask_questions",
        json!({"questions":{"type":"array","items":{
            "type":"object","properties":{"question":{"type":"string"},"options":names},
            "required":["question"],"additionalProperties":false
        }}}),
    ));
    let outline = json!({"title":{"type":"string"},"summary":{"type":"string"},"todo":names});
    functions.push(("update_plan", outline.clone()));
    functions.push((
        "complete_todo_items",
        json!({"indices":{"type":"array","items":{"type":"integer","minimum":1}}}),
    ));
    if agent {
        functions.push(("play", json!({})));
    } else {
        functions.push(("finalize_plan",json!({"name":{"type":"string"},"plan":{
            "type":"object","properties":outline,"required":["title","summary","todo"],"additionalProperties":false
        }})));
    }
    Value::Array(functions.into_iter().map(|(name, properties)| {
        let required = properties.as_object().unwrap().keys().filter(|key|key.as_str()!="members").collect::<Vec<_>>();
        json!({"type":"function","function":{"name":name,"parameters":{
            "type":"object","properties":properties,"required":required,"additionalProperties":false
        }}})
    }).collect())
}

pub(super) struct Batch {
    pub message: Value,
    pub calls: Vec<(String, Command)>,
}

impl Batch {
    pub fn parse(content: &str, items: &[Value]) -> Option<Self> {
        if items.is_empty() || items.len() > config::assistant().tool_limit {
            return None;
        }
        let mut ids = HashSet::new();
        let mut calls = Vec::new();
        let mut wire = Vec::new();
        for item in items {
            let id = item["id"].as_str()?;
            if id.trim().is_empty() || !ids.insert(id) || item["type"] != "function" {
                return None;
            }
            let name = item["function"]["name"].as_str()?;
            let args = item["function"]["arguments"].as_str()?;
            let mut fields: serde_json::Map<String, Value> = serde_json::from_str(args).ok()?;
            if fields.contains_key("tool") || (name == "play" && !fields.is_empty()) {
                return None;
            }
            fields.insert("tool".into(), Value::String(name.into()));
            let tool = serde_json::from_value(Value::Object(fields)).ok()?;
            calls.push((id.to_owned(), tool));
            wire.push(json!({"id":id,"type":"function","function":{"name":name,"arguments":args}}));
        }
        let message = json!({"role":"assistant","content":content,"tool_calls":wire});
        Some(Self { message, calls })
    }
}

#[derive(Default)]
struct PartialCall {
    id: String,
    name: String,
    arguments: String,
}

#[derive(Default)]
pub(super) struct Fragments(BTreeMap<usize, PartialCall>);

impl Fragments {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn append(&mut self, deltas: &Value) -> Option<()> {
        for part in deltas.as_array()? {
            let index = usize::try_from(part["index"].as_u64()?).ok()?;
            if index >= config::assistant().tool_limit
                || (!part["type"].is_null() && part["type"] != "function")
            {
                return None;
            }
            let call = self.0.entry(index).or_default();
            if let Some(id) = part["id"].as_str() {
                if !call.id.is_empty() && id != call.id {
                    return None;
                }
                call.id = id.to_owned();
            }
            for (target, key) in [(&mut call.name, "name"), (&mut call.arguments, "arguments")] {
                let fragment = &part["function"][key];
                if !fragment.is_null() {
                    target.push_str(fragment.as_str()?);
                }
            }
        }
        Some(())
    }

    pub fn finish(self, content: &str) -> Option<Reply> {
        let mut wire = Vec::new();
        for (index, call) in self.0 {
            if index != wire.len() {
                return None;
            }
            wire.push(json!({"id":call.id,"type":"function","function":{"name":call.name,"arguments":call.arguments}}));
        }
        Batch::parse(content, &wire).map(Reply::Calls)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_does_not_offer_play() {
        for agent in [false, true] {
            let defs = definitions(agent);
            assert_eq!(
                defs.as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["function"]["name"] == "play"),
                agent
            );
        }
    }

    #[test]
    fn reject_entire_batch_before_dispatch() {
        let call = json!({"id":"a","type":"function","function":{"name":"api","arguments":r#"{"classes":[]}"#}});
        assert!(Batch::parse("", &[call.clone(), call.clone()]).is_none());
        for (name, args) in [
            ("api", r#"{"tool":"play"}"#),
            ("play", "[]"),
            ("results", "{}"),
            ("read_script", "{}"),
        ] {
            let bad = json!({"id":"b","type":"function","function":{"name":name,"arguments":args}});
            assert!(Batch::parse("", &[call.clone(), bad]).is_none());
        }
    }
}

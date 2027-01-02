//! Follow-up calls only extend an in-memory plan. The editor reviews one transaction.
use super::{plan::Plan, provider::Provider};
use crate::config;
use serde_json::{json, Value};
use std::sync::mpsc::Sender;

pub(super) enum Event {
    Step(usize),
    Tool(super::tools::Call),
    Check(Plan, Sender<Result<Plan, String>>),
    Delta(String),
    Done(Result<Answer, String>),
}

pub(super) enum Answer {
    Text(String),
    Edit(Plan),
}

pub(super) fn run(
    mut provider: Provider,
    mut messages: Vec<Value>,
    agent: bool,
    tx: Sender<Event>,
    ctx: egui::Context,
) {
    let notify = |event| {
        let sent = tx.send(event).is_ok();
        ctx.request_repaint();
        sent
    };
    let result = (|| {
        let t = &config::ui_text().assistant;
        let limits = config::assistant();
        let mut combined = Plan::default();
        let mut corrected = false;
        let mut tools = 0;
        let mut parts = 0;
        let steps = limits.tool_limit + if agent { limits.step_limit } else { 1 };
        for step in 1..=steps {
            if !notify(Event::Step(step)) {
                return Err(t.failed.clone());
            }
            let send = |provider: &Provider| {
                provider.request(&messages)?.complete(|chunk| {
                    notify(Event::Delta(chunk));
                })
            };
            let reply = match send(&provider) {
                // Some compatible servers reject streaming with a plain bad request.
                Err(error) if !provider.disable_stream && error.starts_with(&t.bad_request) => {
                    provider.disable_stream = true;
                    send(&provider)?
                }
                result => result?,
            };
            let raw = reply.trim();
            let raw = raw
                .strip_prefix("```json")
                .and_then(|v| v.strip_suffix("```"))
                .unwrap_or(raw);
            if let Ok(tool) = serde_json::from_str::<super::tools::Tool>(raw) {
                tools += 1;
                if tools > limits.tool_limit || step == steps {
                    return Err(t.tool_limit.clone());
                }
                let (response, rx) = std::sync::mpsc::channel();
                let result = if !agent && matches!(tool, super::tools::Tool::Play) {
                    json!({"error":t.bad_tool})
                } else {
                    if !notify(Event::Tool(super::tools::Call { tool, response })) {
                        return Err(t.failed.clone());
                    }
                    rx.recv().map_err(|_| t.failed.clone())?
                };
                messages.push(json!({"role":"assistant","content":reply}));
                messages.push(json!({"role":"user","content":json!({"toolResult":result,"remainingCalls":steps-step,"remainingTools":limits.tool_limit-tools}).to_string()}));
                continue;
            }
            if blocked(&reply) {
                if corrected || step == steps || tools >= limits.tool_limit {
                    return Err(t.unsupported_asset.clone());
                }
                corrected = true;
                tools += 1;
                messages.push(json!({"role":"user","content":t.unsupported_asset}));
                continue;
            }
            if !agent {
                return Ok(Answer::Text(reply));
            }
            let part = match Plan::parse(&reply) {
                Ok(part) => part,
                // A prose answer to a question is not a broken proposal.
                Err(_) if combined.operations.is_empty() && !reply.contains('{') => {
                    return Ok(Answer::Text(reply));
                }
                Err(error) => return Err(error),
            };
            parts += 1;
            let more = part.more;
            if more && parts >= limits.step_limit {
                return Err(t.limit.clone());
            }
            combined.append(part)?;
            if !more {
                if combined.operations.is_empty() {
                    return Ok(Answer::Edit(combined));
                }
                let (response, rx) = std::sync::mpsc::channel();
                if !notify(Event::Check(std::mem::take(&mut combined), response)) {
                    return Err(t.failed.clone());
                }
                match rx.recv().map_err(|_| t.failed.clone())? {
                    Ok(checked) => return Ok(Answer::Edit(checked)),
                    Err(error) if !corrected && step < steps && tools < limits.tool_limit => {
                        corrected = true;
                        tools += 1;
                        messages.push(json!({"role":"assistant","content":reply}));
                        messages.push(json!({"role":"user","content":json!({"validationError":error,"replaceWholePlan":true,"remainingCalls":steps-step}).to_string()}));
                        continue;
                    }
                    Err(error) => return Err(error),
                }
            }
            messages.push(json!({"role":"assistant","content":reply}));
            messages.push(json!({"role":"user","content":json!({"continue":true,"remainingCalls":steps-step,"remainingOperations":limits.operation_limit-combined.operations.len()}).to_string()}));
        }
        Err(t.limit.clone())
    })();
    notify(Event::Done(result));
}
pub(super) fn blocked(reply: &str) -> bool {
    let text = reply.to_ascii_lowercase();
    config::assistant()
        .forbidden_schemes
        .iter()
        .any(|prefix| text.contains(prefix))
}

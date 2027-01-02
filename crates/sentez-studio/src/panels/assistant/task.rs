//! Follow-up calls only extend an in-memory plan. The editor reviews one transaction.
use super::{
    native::Reply,
    plan::Plan,
    provider::Provider,
    tools::{Call, Command, Tool},
};
use crate::config;
use serde_json::{json, Value};
use std::sync::mpsc::Sender;

pub(super) enum Event {
    Step(usize, super::budget::Usage),
    Questions(super::questions::Form),
    Finished(super::activity::Status),
    Outline(super::outline::Action, Sender<Value>),
    Tool(super::tools::Call),
    Check(Plan, Sender<Result<Plan, String>>),
    Delta(String),
    Done(Result<Answer, String>),
}

pub(super) enum Answer {
    Text(String),
    Edit(Plan),
}

fn invoke(command: Command, agent: bool, notify: &impl Fn(Event) -> bool) -> Result<Value, String> {
    let t = &config::ui_text().assistant;
    let (response, rx) = std::sync::mpsc::channel();
    let event = match command {
        Command::Editor(Tool::Play) if !agent => return Ok(json!({"error":t.bad_tool})),
        Command::Editor(tool) => Event::Tool(Call { tool, response }),
        Command::Questions(request) => {
            let Some(form) = super::questions::Form::new(request, response) else {
                return Ok(json!({"error":t.bad_tool}));
            };
            Event::Questions(form)
        }
        Command::Outline(action) => Event::Outline(action, response),
    };
    if !notify(event) {
        return Err(t.failed.clone());
    }
    let result = rx.recv().map_err(|_| t.failed.clone())?;
    notify(Event::Finished(super::activity::Status::from_result(
        &result,
    )));
    Ok(result)
}

fn request_turn(
    provider: &mut Provider,
    messages: &mut Vec<Value>,
    window: &mut super::budget::Window,
    native: &mut Option<bool>,
    step: usize,
    notify: &impl Fn(Event) -> bool,
) -> Result<Reply, String> {
    let t = &config::ui_text().assistant;
    loop {
        let request = window.request(provider, messages, *native)?;
        if !notify(Event::Step(step, request.usage)) {
            return Err(t.failed.clone());
        }
        let result = request.turn(|chunk| {
            notify(Event::Delta(chunk));
        });
        match result {
            Err(error) if error.starts_with(&t.bad_request) => {
                // Keep the function schemas once a response depends on tool IDs.
                if native.is_some() && step == 1 {
                    *native = None;
                } else if !provider.disable_stream {
                    provider.disable_stream = true;
                } else {
                    return Err(error);
                }
            }
            other => return other,
        }
    }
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
        let mut native = Some(agent);
        let mut window = super::budget::Window::new(&messages);
        let mut combined = Plan::default();
        let mut corrected = false;
        let mut tools = 0;
        let mut parts = 0;
        let steps = limits.tool_limit + if agent { limits.step_limit } else { 1 };
        for step in 1..=steps {
            let reply = match request_turn(
                &mut provider,
                &mut messages,
                &mut window,
                &mut native,
                step,
                &notify,
            )? {
                Reply::Text(text) => text,
                Reply::Calls(batch) => {
                    if native.is_none() {
                        return Err(t.bad_tool.clone());
                    }
                    if step == steps || batch.calls.len() > limits.tool_limit - tools {
                        return Err(t.tool_limit.clone());
                    }
                    tools += batch.calls.len();
                    let mut results = Vec::with_capacity(batch.calls.len());
                    for (id, tool) in batch.calls {
                        let result = invoke(tool, agent, &notify)?;
                        let content = json!({"toolResult":result,"remainingCalls":steps-step,"remainingTools":limits.tool_limit-tools});
                        results.push((id, content));
                    }
                    window.protect_batch(messages.len());
                    super::function_calls::follow_up(
                        provider.protocol,
                        &mut messages,
                        batch.message,
                        results,
                    );
                    continue;
                }
            };
            let raw = reply.trim();
            let raw = raw
                .strip_prefix("```json")
                .and_then(|v| v.strip_suffix("```"))
                .unwrap_or(raw);
            if let Ok(tool) = serde_json::from_str::<Command>(raw) {
                tools += 1;
                if tools > limits.tool_limit || step == steps {
                    return Err(t.tool_limit.clone());
                }
                let result = invoke(tool, agent, &notify)?;
                window.protect_batch(messages.len());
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

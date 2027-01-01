//! Follow-up calls only extend an in-memory plan. The editor reviews one transaction.
use super::{plan::Plan, provider::Provider};
use crate::config;
use serde_json::{json, Value};
use std::sync::mpsc::Sender;

pub(super) enum Event {
    Step(usize),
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
    multi: bool,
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
        let steps = if agent && multi { limits.step_limit } else { 1 };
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
            let more = part.more;
            combined.append(part)?;
            if !more {
                return Ok(Answer::Edit(combined));
            }
            messages.push(json!({"role":"assistant","content":reply}));
            messages.push(json!({"role":"user","content":json!({"continue":true,"remainingCalls":steps-step,"remainingOperations":limits.operation_limit-combined.operations.len()}).to_string()}));
        }
        Err(t.limit.clone())
    })();
    notify(Event::Done(result));
}

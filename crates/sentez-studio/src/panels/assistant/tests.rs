use super::*;
use sentez_types::{names as n, Variant};
use serde_json::json;

fn plan(operations: serde_json::Value) -> Plan {
    Plan::parse(&json!({"message":"Ready","operations":operations}).to_string()).unwrap()
}

#[test]
fn documented_scene_and_script_apply_as_one_step() {
    let mut s = EditorSession::new();
    let example = include_str!("../../../../../docs/ASSISTANT.md")
        .split("```json")
        .nth(2)
        .unwrap()
        .split("```")
        .next()
        .unwrap();
    let proposal = Plan::parse(example).unwrap();
    Snapshot::new(&s, false).apply(&mut s, &proposal).unwrap();
    let [model, part, script] = s.selection[..] else {
        panic!("expected three instances")
    };
    {
        let dm = s.dm.borrow();
        assert_eq!(dm.parent(part), Some(model));
        assert_eq!(dm.name(part), "Floor");
        assert_eq!(dm.property(part, n::Anchored), Some(Variant::Bool(true)));
        assert_eq!(dm.parent(script), dm.find_service(n::ServerScriptService));
        assert!(s.open_scripts.contains(&script));
    }
    s.undo();
    assert!(!s.dm.borrow().is_in_game(model));
    assert!(!s.dm.borrow().is_in_game(script));
    s.redo();
    assert_eq!(s.dm.borrow().parent(part), Some(model));
}

#[test]
fn syntax_error_rolls_back_every_prior_change() {
    let mut s = EditorSession::new();
    let snapshot = Snapshot::new(&s, false);
    let p = plan(json!([
        {"op":"create","id":"block","class":"Part","parent":"Workspace"},
        {"op":"create","id":"logic","class":"Script","parent":"block","properties":{"Source":"local ="}}]));
    let error = snapshot.apply(&mut s, &p).unwrap_err();
    assert!(error.contains("Source"), "{error}");
    assert!(snapshot == Snapshot::new(&s, false));
}

#[test]
fn selection_edits_require_current_target_and_source_consent() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let id = s.primary().unwrap();
    let p = plan(json!([{"op":"set","target":0,"properties":{"Source":"print(42)"}}]));
    let before = Snapshot::new(&s, false);
    let messages = context::messages(&s, &before, true, &History::default(), "go");
    let data: serde_json::Value =
        serde_json::from_str(messages.last().unwrap()["content"].as_str().unwrap()).unwrap();
    assert!(data["selection"][0].get("Source").is_none());
    assert!(before.apply(&mut s, &p).is_err());
    let consent = Snapshot::new(&s, true);
    consent.apply(&mut s, &p).unwrap();
    assert_eq!(
        s.dm.borrow().property(id, n::Source),
        Some(Variant::String("print(42)".into()))
    );
    assert!(consent.apply(&mut s, &p).is_err());
    let changed = Snapshot::new(&s, true);
    s.clear_selection();
    assert!(changed.apply(&mut s, &p).is_err());
}

#[test]
fn rejects_unknown_actions_and_incomplete_completions() {
    assert!(Plan::parse(r#"{"message":"ok","operations":[{"op":"run"}]}"#).is_err());
    assert!(Plan::parse(r#"{"message":"ok","extra":true}"#).is_err());
    assert_eq!(
        provider::decode(br#"{"choices":[{"message":{"content":"ok"}}]}"#)
            .and_then(native::Reply::into_text)
            .as_deref(),
        Some("ok")
    );
    assert!(provider::decode(
        br#"{"choices":[{"finish_reason":"length","message":{"content":"ok"}}]}"#
    )
    .is_none());
}

#[test]
fn provider_uses_https_or_loopback_and_rejects_header_injection() {
    let mut provider = Provider {
        model: "model".into(),
        ..Default::default()
    };
    for base in [
        "http://127.0.0.1:1234/v1",
        "https://example.org/v1/chat/completions",
    ] {
        provider.base = base.into();
        assert!(provider.request(&[]).is_ok());
    }
    for base in [
        "http://example.org",
        "https://user:pass@example.org",
        "file:///tmp",
        "https://example.org/?key=1",
    ] {
        provider.base = base.into();
        assert!(provider.request(&[]).is_err());
    }
    provider.base = "https://example.org/v1".into();
    provider.key = "key\r\nInjected: true".into();
    assert!(provider.request(&[]).is_err());
}

#[test]
fn local_chat_completions_round_trip() {
    use std::net::TcpListener;
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let provider = Provider {
        base: format!("http://{}/v1", listener.local_addr().unwrap()),
        model: "demo".into(),
        key: "fake-key".into(),
        ..Default::default()
    };
    let prompt = json!({"role":"user","content":"Bir kapı\nprint(\"test\")"});
    let request = provider.request(std::slice::from_ref(&prompt)).unwrap();
    let client = std::thread::spawn(move || request.complete(|_| {}));
    let (connection, body) = read_request(&listener, &client);
    assert_eq!(body["messages"][0], prompt);
    assert!(body.get("tools").is_none());
    respond(
        connection,
        "200 OK",
        json!({"choices":[{"message":{"content":"hello"}}]}),
    );
    assert_eq!(client.join().unwrap().unwrap(), "hello");
}

fn read_request<T>(
    listener: &std::net::TcpListener,
    client: &std::thread::JoinHandle<T>,
) -> (std::net::TcpStream, serde_json::Value) {
    use std::io::{BufRead, BufReader, Read};
    use std::time::{Duration, Instant};
    listener.set_nonblocking(true).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let connection = loop {
        match listener.accept() {
            Ok((socket, _)) => break socket,
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                assert!(
                    !client.is_finished() && Instant::now() < deadline,
                    "No request from system curl"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(e) => panic!("{e}"),
        }
    };
    connection.set_nonblocking(false).unwrap();
    connection
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut input = BufReader::new(&connection);
    let mut length = None;
    let mut authorized = false;
    let mut lines = input.by_ref().lines().map(Result::unwrap);
    assert_eq!(lines.next().unwrap(), "POST /v1/chat/completions HTTP/1.1");
    for line in lines {
        if line.is_empty() {
            break;
        }
        authorized |= line == "Authorization: Bearer fake-key";
        if let Some(size) = line.to_ascii_lowercase().strip_prefix("content-length: ") {
            length = Some(size.parse::<usize>().unwrap());
        }
    }
    assert!(authorized);
    let mut bytes = vec![0; length.unwrap()];
    input.read_exact(&mut bytes).unwrap();
    let body: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["model"], "demo");
    (connection, body)
}

fn respond(mut connection: std::net::TcpStream, status: &str, reply: serde_json::Value) {
    use std::io::Write;
    let reply = reply.to_string();
    write!(
        connection,
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    )
    .unwrap();
}

#[test]
fn native_calls_round_trip_through_editor_approval_and_compatible_fallback() {
    for fallback in [false, true] {
        let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        let provider = Provider {
            base: format!("http://{}/v1", listener.local_addr().unwrap()),
            model: "demo".into(),
            key: "fake-key".into(),
            ..Default::default()
        };
        let (tx, events) = mpsc::channel();
        let client = std::thread::spawn(move || {
            task::run(
                provider,
                vec![json!({"role":"user","content":"inspect"})],
                false,
                tx,
                egui::Context::default(),
            );
        });
        let (connection, body) = read_request(&listener, &client);
        assert!(body["tools"].is_array());
        if fallback {
            respond(
                connection,
                "400 Bad Request",
                json!({"error":"unsupported"}),
            );
        } else {
            let call = json!({"id":"call-1","type":"function","function":{"name":"read_script","arguments":r#"{"index":2}"#}});
            respond(
                connection,
                "200 OK",
                json!({"choices":[{"finish_reason":"tool_calls","message":{"content":null,"tool_calls":[call]}}]}),
            );
            assert!(matches!(events.recv().unwrap(), Event::Step(1, _)));
            let Event::Tool(call) = events
                .recv_timeout(std::time::Duration::from_secs(10))
                .unwrap()
            else {
                panic!("missing approval")
            };
            assert!(matches!(call.tool, tools::Tool::ReadScript { index: 2 }));
            call.response.send(json!({"error":"declined"})).unwrap();
        }
        let (connection, body) = read_request(&listener, &client);
        if fallback {
            assert!(body.get("tools").is_none());
            assert_eq!(body["messages"].as_array().unwrap().len(), 1);
        } else {
            assert_eq!(body["messages"][1]["tool_calls"][0]["id"], "call-1");
            let result = &body["messages"][2];
            assert_eq!(result["role"], "tool");
            assert_eq!(result["tool_call_id"], "call-1");
            assert!(result["content"].as_str().unwrap().contains("declined"));
        }
        respond(
            connection,
            "200 OK",
            json!({"choices":[{"message":{"content":"finished"}}]}),
        );
        client.join().unwrap();
        assert!(events
            .try_iter()
            .any(|e| matches!(e,Event::Done(Ok(Answer::Text(text))) if text=="finished")));
    }
}

#[test]
fn partial_streams_are_visible_but_not_committable() {
    let input = "data: {\"choices\":[{\"delta\":{\"content\":\"ışık\"}}]}\r\n\r\n";
    let mut parts = Vec::new();
    assert!(stream::read(input.as_bytes(), |part| parts.push(part)).is_none());
    assert_eq!(parts, ["ışık"]);
    let complete = format!("{input}data: [DONE]\n\n");
    assert_eq!(
        stream::read(complete.as_bytes(), |_| {})
            .and_then(native::Reply::into_text)
            .as_deref(),
        Some("ışık")
    );
    let limited = format!(
        "{input}data: {{\"choices\":[{{\"finish_reason\":\"length\"}}]}}\n\ndata: [DONE]\n"
    );
    assert!(stream::read(limited.as_bytes(), |_| {}).is_none());
}

#[test]
fn requests_carry_the_tree_and_recent_errors() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    s.log.push(sentez_luau::LogKind::Error, "line 12", 0.);
    let snapshot = Snapshot::new(&s, false);
    let messages = context::messages(&s, &snapshot, true, &History::default(), "debug");
    let data: serde_json::Value =
        serde_json::from_str(messages.last().unwrap()["content"].as_str().unwrap()).unwrap();
    assert_eq!(data["diagnostics"][0]["text"], "line 12");
    assert!(data["hierarchy"]["nodes"].as_array().unwrap().len() > 1);
    assert!(data["selection"][0].get(n::Source).is_none());
}

#[test]
fn follow_up_can_reference_first_stage_and_undo_together() {
    let mut s = EditorSession::new();
    let mut total = Plan::default();
    let first=Plan::parse(r#"{"message":"group","more":true,"operations":[{"op":"create","id":"group","class":"Model","parent":"Workspace"}]}"#).unwrap();
    assert!(first.more);
    total.append(first).unwrap();
    total
        .append(plan(
            json!([{"op":"create","id":"piece","class":"Part","parent":"group"}]),
        ))
        .unwrap();
    Snapshot::new(&s, false).apply(&mut s, &total).unwrap();
    let model = s.selection[0];
    assert_eq!(s.dm.borrow().parent(s.selection[1]), Some(model));
    s.undo();
    assert!(!s.dm.borrow().is_in_game(model));
}

#[test]
fn script_review_marks_removals_and_insertions() {
    let patch = diff::compare("print(1)\n", "print(2)\n");
    assert!(patch.contains("-print(1)") && patch.contains("+print(2)"));
}

#[test]
fn repeated_replacements_cannot_hide_an_earlier_script_change() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let snapshot = Snapshot::new(&s, true);
    let p = plan(json!([
        {"op":"set","target":0,"properties":{"Source":"print(1)"}},
        {"op":"set","target":0,"properties":{"Source":"print(2)"}}
    ]));
    assert!(snapshot.apply(&mut s, &p).is_err());
    assert!(snapshot == Snapshot::new(&s, true));
}

#[test]
fn normalize_compatible_provider_routes_and_report_http_errors() {
    let url = "https://sentez-api.vercel.app/v1/chat/completions";
    for input in [
        "sentez-api.vercel.app/v1",
        "https://sentez-api.vercel.app/v1/",
        "https://sentez-api.vercel.app/v1/models",
        url,
    ] {
        assert_eq!(provider::endpoint(input).as_deref(), Some(url));
    }
    let labels = &config::ui_text().assistant;
    assert!(provider::response_error(401, 22).contains(&labels.unauthorized));
    assert!(provider::response_error(429, 22).contains(&labels.rate));
    assert!(provider::response_error(0, 28).contains(&labels.timeout));
}

#[test]
fn render_composer_and_provider_page_in_a_narrow_dock() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut panel = Assistant::default();
    let mut s = EditorSession::new();
    panel.restore_provider();
    for settings in [false, true] {
        panel.settings.open = settings;
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(300., 460.),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| panel.show(ui, &mut s));
            },
        );
    }
}

#[test]
fn switching_providers_isolates_history_and_drafts() {
    let mut chat = Assistant::default();
    chat.change_endpoint("https://a.example/v1".into());
    chat.prompt = "work in progress".into();
    chat.provider.key = "local-key".into();
    chat.history.turns.push(("hello".into(), "answer".into()));
    chat.change_endpoint("https://b.example/v1".into());
    assert!(
        chat.history.turns.is_empty() && chat.provider.key.is_empty() && chat.prompt.is_empty()
    );
    chat.change_endpoint("a.example/v1/chat/completions".into());
    assert_eq!(chat.history.turns[0].1, "answer");
    assert_eq!(chat.prompt, "work in progress");
}

#[test]
fn another_prompt_cannot_overwrite_an_unreviewed_edit() {
    let mut chat = Assistant::default();
    let s = EditorSession::new();
    chat.proposal = Some((Snapshot::new(&s, true), Plan::default()));
    assert!(chat.send(&egui::Context::default(), &s).is_err());
    assert!(chat.proposal.is_some());
}

#[test]
fn starter_actions_have_matching_icons_and_prompts() {
    let t = &config::ui_text().assistant;
    assert_eq!(t.examples.len(), t.prompts.len());
    assert_eq!(t.examples.len(), config::assistant().chip_icons.len());
    for icon in &config::assistant().chip_icons {
        assert!(crate::ui::icons::has(icon))
    }
}

#[test]
fn model_refresh_handles_a_single_choice_and_preserves_explicit_model() {
    let mut panel = Assistant::default();
    for model in ["first", "second"] {
        let (sender, receiver) = mpsc::channel();
        panel.settings.fetch = Some(receiver);
        sender.send(Ok(vec![model.into()])).unwrap();
        panel.poll_models();
        assert_eq!(panel.provider.model, "first");
        assert_eq!(panel.settings.models, [model]);
    }
}
#[test]
fn preview_accepts_rooted_paths_and_class_named_ids_without_editing() {
    let mut s = EditorSession::new();
    let before = Snapshot::new(&s, true);
    let p = plan(json!([
    {"op":"create","class":"Model","parent":"game.Workspace","id":"Model","properties":{"Name":"Ship"}},
    {"op":"create","class":"Part","parent":"DataModel.Workspace.Ship","id":"Part"},
    {"op":"create","class":"Part","parent":"Model","id":"deck"}
    ]));
    before.preview(&s, &p).unwrap();
    assert!(before == Snapshot::new(&s, true));
    before.apply(&mut s, &p).unwrap();
    let dm = s.dm.borrow();
    assert_eq!(dm.parent(s.selection[1]), Some(s.selection[0]));
    assert_eq!(dm.parent(s.selection[2]), Some(s.selection[0]));
}
#[test]
fn preview_explains_invalid_paths_and_selection() {
    let s = EditorSession::new();
    let snapshot = Snapshot::new(&s, true);
    let bad = plan(
        json!([{"op":"create","id":"block","class":"Part","parent":"game.Workspace.Missing"}]),
    );
    assert!(snapshot
        .preview(&s, &bad)
        .unwrap_err()
        .contains("Workspace.Missing"));
    let bad = plan(json!([{"op":"set","target":999,"properties":{"Name":"Thing"}}]));
    assert!(snapshot.preview(&s, &bad).unwrap_err().contains("@999"));
    assert!(task::blocked("RBXASSETID://123"));
    assert!(!task::blocked("project://id:abc"));
}
#[test]
fn tools_use_hierarchy_indices_and_require_consent() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let snap = Snapshot::new(&s, true);
    let index = context::nodes(&s.dm.borrow())
        .0
        .iter()
        .position(|node| Some(node.0) == s.primary())
        .unwrap();
    for allow in [false, true] {
        let (response, rx) = mpsc::channel();
        let call = tools::Call {
            tool: tools::Tool::ReadScript { index },
            response,
        };
        assert!(call.respond(&s, &snap, allow).is_none());
        assert_eq!(rx.recv().unwrap()["source"].is_string(), allow);
    }
    let data = context::api(&[n::Part.into(), "FakeClass".into()], &[]);
    assert!(data["FakeClass"].is_null());
    assert!(data[n::Part]["members"][n::Name].is_object());
}
#[test]
fn retry_preserves_original_thread() {
    let mut a = Assistant::default();
    a.history.turns.push(("first".into(), "one".into()));
    a.history.turns.push(("second".into(), "two".into()));
    a.branch(1);
    assert_eq!(a.history.turns.len(), 1);
    assert_eq!(a.chats[0].turns.len(), 2);
    assert_eq!(a.prompt, "second");
}
#[test]
fn duplicate_paths_are_never_resolved_arbitrarily() {
    let s = EditorSession::new();
    let p = plan(json!([
    {"op":"create","id":"a","class":"Model","parent":"Workspace","properties":{"Name":"Same"}},
    {"op":"create","id":"b","class":"Model","parent":"Workspace","properties":{"Name":"Same"}},
    {"op":"create","id":"piece","class":"Part","parent":"Workspace.Same"}
    ]));
    assert!(Snapshot::new(&s, true)
        .preview(&s, &p)
        .unwrap_err()
        .contains("Workspace.Same"));
}
#[test]
fn cancellation_is_scoped_to_one_provider_request_chain() {
    let mut provider = Provider::default();
    let guard = provider.transport.guard();
    let old = provider.clone();
    drop(guard);
    assert!(old.transport.stopped());
    let _new = provider.transport.guard();
    assert!(!provider.transport.stopped());
    assert!(old.transport.stopped());
    assert!(provider::decode(
        br#"{"choices":[{"finish_reason":"content_filter","message":{"content":"partial"}}]}"#
    )
    .is_none());
}
#[test]
fn inspect_instance_never_discloses_source() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let snap = Snapshot::new(&s, true);
    let index = context::nodes(&s.dm.borrow())
        .0
        .iter()
        .position(|node| Some(node.0) == s.primary())
        .unwrap();
    let (response, rx) = mpsc::channel();
    let call = tools::Call {
        tool: tools::Tool::InspectInstance {
            index,
            properties: vec![n::Name.into(), n::Source.into()],
        },
        response,
    };
    assert!(call.respond(&s, &snap, true).is_none());
    let result = rx.recv().unwrap();
    assert!(result["values"].get(n::Source).is_none());
    assert!(result["values"].get(n::Name).is_some());
}
#[test]
fn assistant_uses_script_editor_tokens_and_reflected_defaults() {
    let source = "local value = 42";
    let job = crate::script_editor::highlight_snippet(source, &egui::FontId::monospace(12.));
    assert_eq!(job.text, source);
    assert!(job.sections.len() > 1);
    let api = context::api(&[n::Part.into()], &[n::Name.into()]);
    assert_eq!(api[n::Part]["members"].as_object().unwrap().len(), 1);
    assert!(api[n::Part]["members"][n::Name].get("default").is_some());
    assert!(api[n::Part]["ancestry"].as_array().unwrap().len() > 1);
}
#[test]
fn contextual_drafts_select_the_script_without_sending() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let target = s.primary().unwrap();
    s.clear_selection();
    let mut chat = Assistant::default();
    chat.prompt.push_str("Existing draft");
    chat.queued = Some(super::super::Draft {
        epoch: s.documents.epoch,
        target: Some(target),
        prompt: "Review".into(),
    });
    chat.prepare_draft(&mut s);
    assert_eq!(s.primary(), Some(target));
    assert_eq!(chat.prompt, "Existing draft\nReview");
    assert!(chat.pending.is_none());
    chat.queued = Some(super::super::Draft {
        epoch: s.documents.epoch.wrapping_add(1),
        target: None,
        prompt: "stale".into(),
    });
    chat.prepare_draft(&mut s);
    assert!(!chat.prompt.contains("stale"));
}
#[test]
fn search_returns_readable_indices_and_only_shares_approved_matches() {
    let mut s = EditorSession::new();
    let snapshot = Snapshot::new(&s, true);
    let proposal = plan(
        json!([{"op":"create","id":"logic","class":"Script","parent":"ServerScriptService","properties":{"Name":"ProbeMarker","Source":"-- comment\nprint('UniqueProbeText')"}}]),
    );
    snapshot.apply(&mut s, &proposal).unwrap();
    let id = s.primary().unwrap();
    let snapshot = Snapshot::new(&s, true);
    let result = search::find(&s.dm.borrow(), "probemarker", false);
    let index = result["matches"][0]["index"].as_u64().unwrap() as usize;
    assert_eq!(search::at(&s.dm.borrow(), index), Some(id));
    for allow in [false, true] {
        let (response, rx) = mpsc::channel();
        let mut call = tools::Call {
            tool: tools::Tool::SearchScripts {
                query: "uniqueprobetext".into(),
            },
            response,
        };
        call.prepare(&s);
        assert!(call.respond(&s, &snapshot, allow).is_none());
        let data = rx.recv().unwrap();
        if allow {
            assert_eq!(data["matches"][0]["index"], index);
            assert_eq!(data["matches"][0]["line"], 2);
        } else {
            assert!(data.get("matches").is_none())
        }
    }
}
#[test]
fn settings_snapshot_opens_without_a_saved_key() {
    let args = crate::cli::parse(["--assistant-settings".to_owned()].into_iter()).unwrap();
    assert!(args.assistant && args.assistant_settings);
    let mut panel = Assistant::default();
    panel.snapshot(true);
    panel.restore_provider();
    assert!(panel.settings.open && panel.provider.key.is_empty());
}
#[test]
fn selected_source_patch_is_reviewed_before_commit() {
    let mut s = EditorSession::new();
    s.insert(n::Script);
    let id = s.primary().unwrap();
    let original = "local speed = 4\nprint(speed)";
    let initial = plan(json!([{"op":"set","target":0,"properties":{"Source":original}}]));
    Snapshot::new(&s, true).apply(&mut s, &initial).unwrap();
    let request = || {
        plan(
            json!([{"op":"set","target":0,"properties":{"Source":[{"find":"speed = 4","replace":"speed = 8"}]}}]),
        )
    };
    assert!(patch::prepare(&s, &Snapshot::new(&s, false), request()).is_err());
    let snap = Snapshot::new(&s, true);
    let checked = patch::prepare(&s, &snap, request()).unwrap();
    assert_eq!(crate::script_editor::source_of(&s, id), original);
    assert!(diff::build(&s, &snap, &checked)[&0].contains("+local speed = 8"));
    snap.apply(&mut s, &checked).unwrap();
    assert_eq!(
        crate::script_editor::source_of(&s, id),
        "local speed = 8\nprint(speed)"
    );
    s.undo();
    assert_eq!(crate::script_editor::source_of(&s, id), original);
}
#[test]
fn composer_reserves_a_second_action_row_only_in_narrow_panels() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut panel = Assistant::default();
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default()
            .show(ctx, |ui| {
                // A Ui's minimum width cannot shrink after set_width.
                let measure = |ui: &mut egui::Ui, panel: &Assistant, width| {
                    ui.scope(|ui| {
                        ui.set_width(width);
                        assert_eq!(ui.available_width(), width);
                        panel.composer_size(ui)
                    })
                    .inner
                };
                let (input, wide, caption) = measure(ui, &panel, 420.);
                assert!(caption);
                let (_, narrow, _) = measure(ui, &panel, 300.);
                assert!(narrow > wide);
                panel.prompt = "line\n".repeat(40);
                let (long, _, _) = measure(ui, &panel, 300.);
                assert!(long > input && long <= config::assistant().max_input_height);
            })
            .inner
    });
}
#[test]
fn native_cards_and_protocol_labels_are_configured() {
    assert_eq!(
        config::ui_text().assistant.protocols.len(),
        protocol::Protocol::ALL.len()
    );
    for (name, base, protocol) in &config::assistant().native_providers {
        assert!(!name.is_empty());
        let route = provider::endpoint(base).unwrap();
        assert!(protocol
            .url(&route, "model", true)
            .unwrap()
            .starts_with(base));
    }
}
#[test]
fn chat_fixture_uses_the_selected_project_epoch_and_no_network() {
    let s = EditorSession::new();
    let mut panel = Assistant::default();
    panel.snapshot(false);
    panel.example_chat(&s);
    assert_eq!(panel.epoch, s.documents.epoch);
    assert_eq!(panel.history.turns.len(), 1);
    assert!(panel.pending.is_none() && panel.provider.key.is_empty());
    assert!(panel.history.turns[0].1.contains("```luau"));
}

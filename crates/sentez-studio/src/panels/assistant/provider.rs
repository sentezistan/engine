//! OpenAI-compatible Chat Completions. Keep credentials and prompts off the command line.
use super::{
    native::{Batch, Reply},
    protocol::Protocol,
};
use crate::config;
use serde_json::Value;
use std::io::{BufReader, Read, Write};
use std::process::{Command, Stdio};
use url::{Host, Url};

#[derive(Clone, Default)]
pub(super) struct Provider {
    pub base: String,
    pub protocol: Protocol,
    pub model: String,
    pub key: String,
    pub disable_stream: bool,
    pub transport: super::transport::Transport,
}

pub(super) struct Request {
    pub usage: super::budget::Usage,
    endpoint: String,
    input: String,
    protocol: Protocol,
    stream: bool,
    transport: super::transport::Transport,
}

pub(super) fn endpoint(base: &str) -> Option<String> {
    let raw = base.trim();
    if raw.is_empty()
        || raw.starts_with('/')
        || raw.contains('\\')
        || raw.chars().any(char::is_control)
    {
        return None;
    }
    let cfg = config::assistant();
    let mut url = if raw
        .split_once(':')
        .is_some_and(|(_, tail)| tail.starts_with("//"))
    {
        Url::parse(raw)
    } else {
        Url::parse(&format!("{}{raw}", cfg.https_prefix))
    }
    .ok()?;
    let local = match url.host()? {
        Host::Domain(name) => name == "localhost",
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
    };
    if !(url.scheme() == "https" || (local && url.scheme() == "http"))
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return None;
    }
    let suffix = "/chat/completions";
    let path = url.path().trim_end_matches('/');
    let root = [suffix, "/responses", "/models", "/messages"]
        .iter()
        .find_map(|suffix| path.strip_suffix(suffix))
        .unwrap_or(path);
    url.set_path(&format!("{root}{suffix}"));
    Some(url.into())
}

impl Provider {
    pub fn request(&self, messages: &[Value]) -> Result<Request, String> {
        self.with_tools(messages, None)
    }

    pub fn with_tools(&self, messages: &[Value], agent: Option<bool>) -> Result<Request, String> {
        let t = &config::ui_text().assistant;
        let endpoint = endpoint(&self.base).ok_or_else(|| t.bad_provider.clone())?;
        let key = self.key.trim();
        if self.model.trim().is_empty() && !messages.is_empty() {
            return Err(t.no_model.clone());
        }
        if !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(t.bad_provider.clone());
        }
        let model = self.model.trim();
        let stream = !self.disable_stream;
        let endpoint = if messages.is_empty() {
            endpoint
        } else {
            self.protocol
                .url(&endpoint, model, stream)
                .ok_or_else(|| t.no_model.clone())?
        };
        let mut body = self.protocol.body(model, messages, stream);
        if let Some(agent) = agent {
            super::function_calls::install(&mut body, self.protocol, agent);
        }
        let tools = body.get("tools").map_or(0, |tools| tools.to_string().len());
        let body = body.to_string();
        if body.len() > config::assistant().request_limit {
            return Err(t.too_large.clone());
        }
        let usage = super::budget::Usage::measure(body.len(), tools, messages);
        let mut input = String::new();
        // curl's config syntax supports the same quote, slash and newline escapes.
        let mut option = |name: &str, value: String| {
            input.push_str(&format!("{name} = {}\n", Value::String(value)));
        };
        option("header", "Content-Type: application/json".into());
        if !key.is_empty() {
            match self.protocol {
                Protocol::Anthropic => option("header", format!("x-api-key:{key}")),
                Protocol::Gemini => option("header", format!("x-goog-api-key:{key}")),
                _ => option("header", format!("Authorization: Bearer {key}")),
            }
        }
        if self.protocol == Protocol::Anthropic {
            option(
                "header",
                format!(
                    "anthropic-version:{}",
                    config::assistant().anthropic_version
                ),
            );
        }
        if !messages.is_empty() {
            option("data-binary", body);
        }
        Ok(Request {
            usage,
            protocol: self.protocol,
            stream,
            endpoint,
            input,
            transport: self.transport.clone(),
        })
    }
}

#[cfg(windows)]
fn curl() -> Option<Command> {
    use std::os::windows::process::CommandExt;
    let system = std::path::PathBuf::from(std::env::var_os("SystemRoot")?).join("System32");
    let mut command = Command::new(system.join("curl.exe"));
    command.creation_flags(config::assistant().windows_no_window);
    Some(command)
}

#[cfg(not(windows))]
fn curl() -> Option<Command> {
    Some(Command::new("/usr/bin/curl"))
}

pub(super) fn response_error(status: i32, exit: i32) -> String {
    let cfg = config::assistant();
    let t = &config::ui_text().assistant;
    let msg = if cfg.auth_codes.contains(&status) {
        &t.unauthorized
    } else if status == cfg.endpoint_code {
        &t.route
    } else if status == cfg.quota_code {
        &t.rate
    } else if status >= cfg.server_code {
        &t.server
    } else if status > 0 {
        &t.bad_request
    } else if exit == cfg.timeout_code {
        &t.timeout
    } else if cfg.tls_codes.contains(&exit) {
        &t.tls
    } else if cfg.failed_codes.contains(&exit) {
        &t.connection
    } else {
        &t.failed
    };
    format!("{msg} ({})", if status > 0 { status } else { exit })
}
impl Request {
    pub fn models(provider: &Provider) -> Result<Vec<String>, String> {
        let mut request = provider.request(&[])?;
        let base = request.endpoint.trim_end_matches("/chat/completions");
        request.endpoint = format!("{base}/models");
        let raw = request.exchange(|pipe| {
            let data: Value = serde_json::from_reader(pipe).ok()?;
            let (list, id) = if provider.protocol == Protocol::Gemini {
                ("models", "name")
            } else {
                ("data", "id")
            };
            let mut ids: Vec<_> = data[list]
                .as_array()?
                .iter()
                .filter_map(|i| i[id].as_str())
                .map(|s| {
                    if provider.protocol == Protocol::Gemini {
                        s.strip_prefix(config::assistant().model_prefix.trim_start_matches('/'))
                            .unwrap_or(s)
                    } else {
                        s
                    }
                })
                .take(config::assistant().models_limit)
                .map(str::to_owned)
                .collect();
            ids.sort();
            ids.dedup();
            (!ids.is_empty()).then_some(ids)
        })?;
        Ok(raw)
    }

    pub fn complete(self, emit: impl FnMut(String)) -> Result<String, String> {
        self.turn(emit)?
            .into_text()
            .ok_or_else(|| config::ui_text().assistant.wrong_format.clone())
    }

    pub fn turn(self, emit: impl FnMut(String)) -> Result<Reply, String> {
        let protocol = self.protocol;
        let stream = self.stream;
        self.exchange(|pipe| protocol.read(pipe, stream, emit))
    }
    fn exchange<T>(
        self,
        parse: impl FnOnce(&mut dyn std::io::BufRead) -> Option<T>,
    ) -> Result<T, String> {
        let t = &config::ui_text().assistant;
        let failed = || t.failed.clone();
        let limits = config::assistant();
        if self.transport.stopped() {
            return Err(failed());
        }
        let mut child = curl()
            .ok_or_else(failed)?
            .args([
                "--disable",
                "--silent",
                "--no-buffer",
                "--fail",
                "--write-out",
                "%{stderr}%{http_code}",
                "--globoff",
                "--noproxy",
                "localhost,127.0.0.1,::1",
                "--proto",
                "=http,https",
                "--max-time",
            ])
            .arg(limits.timeout_seconds.to_string())
            .args(["--config", "-", "--url", &self.endpoint])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|_| t.curl_missing.clone())?;

        let input = child.stdin.take();
        let output = child.stdout.take();
        if !self.transport.attach(child) {
            return Err(failed());
        }
        let written = input.is_some_and(|mut pipe| pipe.write_all(self.input.as_bytes()).is_ok());
        let reply = output.and_then(|pipe| {
            let mut bounded = pipe.take(limits.response_limit as u64 + 1);
            let result = parse(&mut BufReader::new(&mut bounded));
            if bounded.limit() == 0 {
                None
            } else {
                result
            }
        });
        let mut child = self.transport.take().ok_or_else(failed)?;
        if !written {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|_| failed())?;
        if !written || !status.success() {
            let mut code = String::new();
            if let Some(mut pipe) = child.stderr.take() {
                let _ = pipe.read_to_string(&mut code);
            }
            return Err(response_error(
                code.trim().parse().unwrap_or_default(),
                status.code().unwrap_or_default(),
            ));
        }
        reply.ok_or_else(|| t.wrong_format.clone())
    }
}

pub(super) fn decode(bytes: &[u8]) -> Option<Reply> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    if !value["error"].is_null() {
        return None;
    }
    let choice = &value["choices"][0];
    let message = &choice["message"];
    let reason = choice["finish_reason"].as_str();
    let text = message["content"].as_str().unwrap_or_default();
    if reason == Some("tool_calls") {
        return Batch::parse(text, message["tool_calls"].as_array()?).map(Reply::Calls);
    }
    if reason.is_some_and(|r| r != "stop")
        || !message["tool_calls"].is_null() && !message["tool_calls"].as_array()?.is_empty()
    {
        return None;
    }
    (!text.trim().is_empty()).then(|| Reply::Text(text.trim().to_owned()))
}

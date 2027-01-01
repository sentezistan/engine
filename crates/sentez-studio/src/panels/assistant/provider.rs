//! OpenAI-compatible Chat Completions. Keep credentials and prompts off the command line.
use crate::config;
use serde_json::{json, Value};
use std::io::{BufReader, Read, Write};
use std::process::{Command, Stdio};
use url::{Host, Url};

#[derive(Clone, Default)]
pub(super) struct Provider {
    pub base: String,
    pub model: String,
    pub key: String,
    pub disable_stream: bool,
}

pub(super) struct Request {
    endpoint: String,
    input: String,
}

pub(super) fn endpoint(base: &str) -> Option<String> {
    let mut url = Url::parse(base.trim()).ok()?;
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
    if !path.ends_with(suffix) {
        url.set_path(&format!("{path}{suffix}"));
    } else {
        let path = path.to_owned();
        url.set_path(&path);
    }
    Some(url.into())
}

impl Provider {
    pub fn request(&self, messages: &[Value]) -> Result<Request, String> {
        let t = &config::ui_text().assistant;
        let endpoint = endpoint(&self.base).ok_or_else(|| t.bad_provider.clone())?;
        let key = self.key.trim();
        if self.model.trim().is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(t.bad_provider.clone());
        }
        let body =
            json!({"model":self.model.trim(),"messages":messages,"stream":!self.disable_stream})
                .to_string();
        if body.len() > config::assistant().request_limit {
            return Err(t.too_large.clone());
        }
        let mut input = String::new();
        // curl's config syntax supports the same quote, slash and newline escapes.
        let mut option = |name: &str, value: String| {
            input.push_str(&format!("{name} = {}\n", Value::String(value)));
        };
        option("header", "Content-Type: application/json".into());
        if !key.is_empty() {
            option("header", format!("Authorization: Bearer {key}"));
        }
        option("data-binary", body);
        Ok(Request { endpoint, input })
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

impl Request {
    pub fn complete(self, emit: impl FnMut(String)) -> Result<String, String> {
        let t = &config::ui_text().assistant;
        let failed = || t.failed.clone();
        let limits = config::assistant();
        let mut child = curl()
            .ok_or_else(failed)?
            .args([
                "--disable",
                "--silent",
                "--no-buffer",
                "--fail",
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
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| failed())?;

        let written = child
            .stdin
            .take()
            .is_some_and(|mut pipe| pipe.write_all(self.input.as_bytes()).is_ok());
        let reply = child.stdout.take().and_then(|pipe| {
            let mut bounded = pipe.take(limits.response_limit as u64 + 1);
            let result = super::stream::read(BufReader::new(&mut bounded), emit);
            if bounded.limit() == 0 {
                None
            } else {
                result
            }
        });
        if !written || reply.is_none() {
            let _ = child.kill();
        }
        let status = child.wait().map_err(|_| failed())?;
        if !written || !status.success() {
            return Err(failed());
        }
        reply.ok_or_else(|| t.wrong_format.clone())
    }
}

pub(super) fn decode(bytes: &[u8]) -> Option<String> {
    let value: Value = serde_json::from_slice(bytes).ok()?;
    let choice = &value["choices"][0];
    if choice["finish_reason"] == "length" {
        return None;
    }
    let text = choice["message"]["content"].as_str()?.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

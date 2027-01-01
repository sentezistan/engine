//! OpenAI-compatible Chat Completions. Keep credentials and prompts off the command line.
use crate::config;
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use url::{Host, Url};

#[derive(Default)]
pub(super) struct Provider {
    pub base: String,
    pub model: String,
    pub key: String,
}

pub(super) struct Request {
    endpoint: String,
    input: String,
}

fn endpoint(base: &str) -> Option<String> {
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
    pub fn request(&self, messages: Vec<Value>) -> Result<Request, String> {
        let t = &config::ui_text().assistant;
        let endpoint = endpoint(&self.base).ok_or_else(|| t.bad_provider.clone())?;
        let key = self.key.trim();
        if self.model.trim().is_empty() || !key.bytes().all(|b| b.is_ascii_graphic()) {
            return Err(t.bad_provider.clone());
        }
        let body = json!({"model":self.model.trim(),"messages":messages}).to_string();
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
    fn post(self) -> Option<Vec<u8>> {
        let limits = config::assistant();
        let mut child = curl()?
            .args([
                "--disable",
                "--silent",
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
            .ok()?;
        let mut bytes = Vec::new();
        let written = child
            .stdin
            .take()
            .is_some_and(|mut pipe| pipe.write_all(self.input.as_bytes()).is_ok());
        let success = written
            && child.stdout.take().is_some_and(|pipe| {
                pipe.take(limits.response_limit as u64 + 1)
                    .read_to_end(&mut bytes)
                    .is_ok()
            })
            && bytes.len() <= limits.response_limit;
        if !success {
            let _ = child.kill();
        }
        let status = child.wait().ok()?;
        (success && status.success()).then_some(bytes)
    }

    pub fn complete(self) -> Result<String, String> {
        let t = &config::ui_text().assistant;
        let bytes = self.post().ok_or_else(|| t.failed.clone())?;
        decode(&bytes).ok_or_else(|| t.wrong_format.clone())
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

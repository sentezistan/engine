//! Explicit, single-request attachments. Never persist file paths or content.
use super::protocol::Protocol;
use crate::config;
use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::{
    io::{Cursor, Read},
    path::Path,
    sync::mpsc::{self, Receiver, TryRecvError},
};

struct Attachment {
    name: String,
    data: Content,
}

enum Content {
    Text(String),
    Jpeg(String),
}

#[derive(Default)]
pub(super) struct Draft {
    files: Vec<Attachment>,
    loading: Option<Receiver<Option<Vec<Attachment>>>>,
}

fn load(path: &Path) -> Option<Attachment> {
    let m = config::assistant();
    let file = std::fs::File::open(path).ok()?;
    let meta = file.metadata().ok()?;
    if !meta.is_file() || meta.len() > m.file_limit as u64 {
        return None;
    }
    let mut bytes = Vec::new();
    file.take(m.file_limit as u64 + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    if bytes.is_empty() || bytes.len() > m.file_limit {
        return None;
    }
    let name = path.file_name()?.to_str()?.to_owned();
    let data = decode(&bytes)?;
    Some(Attachment { name, data })
}

fn decode(bytes: &[u8]) -> Option<Content> {
    let m = config::assistant();
    if let Ok(format) = image::guess_format(bytes) {
        if !matches!(format, image::ImageFormat::Png | image::ImageFormat::Jpeg) {
            return None;
        }
        let mut reader = image::ImageReader::with_format(Cursor::new(bytes), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(m.image_dimension as u32);
        limits.max_image_height = Some(m.image_dimension as u32);
        limits.max_alloc = Some(m.image_memory as u64);
        reader.limits(limits);
        let decoded = reader.decode().ok()?;
        let side = m.image_side as u32;
        let rgb = if decoded.width().max(decoded.height()) > side {
            decoded.thumbnail(side, side).into_rgb8()
        } else {
            decoded.into_rgb8()
        };
        let mut jpeg = Vec::new();
        image::codecs::jpeg::JpegEncoder::new(&mut jpeg)
            .encode_image(&rgb)
            .ok()?;
        Some(Content::Jpeg(STANDARD.encode(jpeg)))
    } else {
        let text = std::str::from_utf8(bytes).ok()?;
        if bytes.len() > m.text_file_limit
            || text.chars().any(|c| c.is_control() && !c.is_whitespace())
        {
            return None;
        }
        Some(Content::Text(text.to_owned()))
    }
}

impl Draft {
    pub fn busy(&self) -> bool {
        self.loading.is_some()
    }
    pub fn visible(&self) -> bool {
        self.busy() || !self.files.is_empty()
    }

    pub fn pick(&mut self, ctx: egui::Context) -> Result<(), String> {
        let t = &config::ui_text().assistant;
        let m = config::assistant();
        if self.busy() {
            return Ok(());
        }
        let Some(paths) = rfd::FileDialog::new()
            .set_title(&t.attach_files)
            .pick_files()
        else {
            return Ok(());
        };
        if self.files.len() + paths.len() > m.file_count {
            return Err(t.file_error.clone());
        }
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .spawn(move || {
                let batch = paths.iter().map(|path| load(path)).collect();
                let _ = tx.send(batch);
                ctx.request_repaint();
            })
            .map_err(|_| t.file_error.clone())?;
        self.loading = Some(rx);
        Ok(())
    }

    pub fn poll(&mut self) -> Result<(), String> {
        let Some(rx) = &self.loading else {
            return Ok(());
        };
        let result = rx.try_recv();
        if matches!(result, Err(TryRecvError::Empty)) {
            return Ok(());
        }
        self.loading = None;
        if let Ok(Some(files)) = result {
            self.files.extend(files);
            Ok(())
        } else {
            Err(config::ui_text().assistant.file_error.clone())
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let m = config::assistant();
        let t = &config::ui_text().assistant;
        let mut remove = None;
        egui::ScrollArea::horizontal()
            .id_salt("files")
            .max_height(m.action_height)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(m.action_height);
                    if self.busy() {
                        ui.spinner();
                    }
                    for (i, file) in self.files.iter().enumerate() {
                        ui.push_id(i, |ui| {
                            if ui
                                .button(&file.name)
                                .on_hover_text(&t.detach_file)
                                .clicked()
                            {
                                remove = Some(i);
                            }
                        });
                    }
                });
            });
        if let Some(index) = remove {
            self.files.remove(index);
        }
    }

    pub fn attach(&self, message: &mut Value, protocol: Protocol) -> Result<(), String> {
        let t = &config::ui_text().assistant;
        if self.busy() {
            return Err(t.loading_files.clone());
        }
        if self.files.is_empty() {
            return Ok(());
        }
        let mut context: Value =
            serde_json::from_str(message["content"].as_str().unwrap_or_default())
                .map_err(|_| t.file_error.clone())?;
        let mut images = Vec::new();
        let mut files = Vec::new();
        for file in &self.files {
            match &file.data {
                Content::Text(text) => files.push(json!({"name":file.name,"text":text})),
                Content::Jpeg(data) => {
                    files.push(json!({"name":file.name,"imageIndex":images.len()}));
                    images.push(image_part(protocol, data));
                }
            }
        }
        context["attachments"] = Value::Array(files);
        let text = context.to_string();
        message["content"] = if images.is_empty() {
            Value::String(text)
        } else {
            let part = match protocol {
                Protocol::Gemini => json!({"text":text}),
                Protocol::Responses => json!({"type":"input_text","text":text}),
                _ => json!({"type":"text","text":text}),
            };
            images.insert(0, part);
            Value::Array(images)
        };
        Ok(())
    }
}

fn image_part(protocol: Protocol, data: &str) -> Value {
    let mime = &config::assistant().image_mime;
    match protocol {
        Protocol::Chat => {
            json!({"type":"image_url","image_url":{"url":format!("data:{mime};base64,{data}")}})
        }
        Protocol::Responses => {
            json!({"type":"input_image","image_url":format!("data:{mime};base64,{data}")})
        }
        Protocol::Anthropic => {
            json!({"type":"image","source":{"type":"base64","media_type":mime,"data":data}})
        }
        Protocol::Gemini => json!({"inlineData":{"mimeType":mime,"data":data}}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_binary_and_oversized_text_and_omits_local_paths() {
        assert!(decode(b"binary\0").is_none());
        assert!(decode(&vec![b'x'; config::assistant().text_file_limit + 1]).is_none());
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("script.luau");
        std::fs::write(&path, "print(1)").unwrap();
        let draft = Draft {
            files: vec![load(&path).unwrap()],
            ..Default::default()
        };
        let mut message = json!({"content":"{}"});
        draft.attach(&mut message, Protocol::Chat).unwrap();
        let data: Value = serde_json::from_str(message["content"].as_str().unwrap()).unwrap();
        assert_eq!(data["attachments"][0]["name"], "script.luau");
        assert_eq!(data["attachments"][0]["text"], "print(1)");
    }

    #[test]
    fn image_blocks_match_each_provider() {
        let draft = Draft {
            files: vec![Attachment {
                name: "test.jpg".into(),
                data: Content::Jpeg("abc".into()),
            }],
            ..Default::default()
        };
        for &protocol in Protocol::ALL {
            let mut message = json!({"role":"user","content":"{}"});
            draft.attach(&mut message, protocol).unwrap();
            let body = protocol.body("test", &[message], false);
            match protocol {
                Protocol::Chat => assert_eq!(
                    body["messages"][0]["content"][1]["image_url"]["url"],
                    "data:image/jpeg;base64,abc"
                ),
                Protocol::Responses => {
                    assert_eq!(body["input"][0]["content"][1]["type"], "input_image")
                }
                Protocol::Anthropic => {
                    assert_eq!(body["messages"][0]["content"][1]["source"]["data"], "abc")
                }
                Protocol::Gemini => {
                    assert_eq!(body["contents"][0]["parts"][1]["inlineData"]["data"], "abc")
                }
            }
        }
    }
}

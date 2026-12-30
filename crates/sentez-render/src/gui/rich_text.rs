//! Parse formatting once, before probing scaled font sizes.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) struct Style {
    pub bold: bool,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<Color32>,
    size: Option<f32>,
}

impl Style {
    pub fn format(self, size: f32, base: Color32, group: Tint) -> egui::TextFormat {
        let color = group.apply(self.color.map_or(base, |c| {
            c.gamma_multiply(f32::from(base.a()) / f32::from(u8::MAX))
        }));
        let line = egui::Stroke::new(1., color);
        egui::TextFormat {
            font_id: FontId::proportional(self.size.unwrap_or(size)),
            color,
            italics: self.italic,
            underline: if self.underline {
                line
            } else {
                egui::Stroke::NONE
            },
            strikethrough: if self.strike {
                line
            } else {
                egui::Stroke::NONE
            },
            ..Default::default()
        }
    }
}

fn rgb(value: &str) -> Option<Color32> {
    if let Some(hex) = value.strip_prefix('#') {
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let [_, r, g, b] = u32::from_str_radix(hex, 16).ok()?.to_be_bytes();
        return Some(Color32::from_rgb(r, g, b));
    }
    let mut nums = value
        .strip_prefix("rgb(")?
        .strip_suffix(')')?
        .split(',')
        .map(|s| s.trim().parse::<u8>().ok());
    let result = Color32::from_rgb(nums.next()??, nums.next()??, nums.next()??);
    nums.next().is_none().then_some(result)
}

fn font(mut attrs: &str, style: &mut Style) -> Option<()> {
    while !attrs.trim().is_empty() {
        let (key, rest) = attrs.split_once('=')?;
        let rest = rest.trim_start();
        let quote = rest.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let (value, tail) = rest[1..].split_once(quote)?;
        match key.trim() {
            "color" => style.color = Some(rgb(value)?),
            "size" => {
                style.size = Some(
                    value
                        .parse::<u16>()
                        .ok()?
                        .clamp(1, sentez_dom::gui::text_size_cap()) as f32,
                )
            }
            _ => return None,
        }
        attrs = tail;
    }
    Some(())
}

pub(super) struct Runs {
    pub text: String,
    pub spans: Vec<(std::ops::Range<usize>, Style)>,
}

impl Runs {
    pub fn new(text: String, rich: bool) -> Self {
        if rich {
            if let Some(parsed) = Self::parse(&text) {
                return parsed;
            }
        }
        Self {
            spans: vec![(0..text.len(), Style::default())],
            text,
        }
    }

    fn parse(mut input: &str) -> Option<Self> {
        let mut out = Self {
            text: String::with_capacity(input.len()),
            spans: Vec::new(),
        };
        let mut stack = Vec::new();
        let mut style = Style::default();
        while !input.is_empty() {
            if let Some(tail) = input.strip_prefix('<') {
                let (tag, rest) = tail.split_once('>')?;
                input = rest;
                let tag = tag.trim();
                if let Some(end) = tag.strip_prefix('/') {
                    let (name, old) = stack.pop()?;
                    if name != end {
                        return None;
                    }
                    style = old;
                } else if tag.strip_suffix('/').unwrap_or(tag).trim_end() == "br" {
                    out.push("\n", style);
                } else {
                    let (name, attrs) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
                    stack.push((name, style));
                    match name {
                        "i" => style.italic = true,
                        "b" => style.bold = true,
                        "u" => style.underline = true,
                        "s" => style.strike = true,
                        "font" => font(attrs, &mut style)?,
                        _ => return None,
                    }
                }
            } else {
                let (part, rest) = input.split_at(input.find('<').unwrap_or(input.len()));
                if part.contains('&') {
                    out.push(
                        &part
                            .replace("&lt;", "<")
                            .replace("&gt;", ">")
                            .replace("&quot;", "\"")
                            .replace("&apos;", "'")
                            .replace("&amp;", "&"),
                        style,
                    );
                } else {
                    out.push(part, style);
                }
                input = rest;
            }
        }
        stack.is_empty().then_some(out)
    }

    fn push(&mut self, s: &str, style: Style) {
        let start = self.text.len();
        self.text.push_str(s);
        self.spans.push((start..self.text.len(), style));
    }
}

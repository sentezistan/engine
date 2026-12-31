//! Parse formatting once, before probing scaled font sizes.
use super::*;

#[derive(Clone, Copy, Default)]
pub(super) enum Join {
    #[default]
    Round,
    Bevel,
    Miter,
}

impl Join {
    pub fn diagonal(self) -> f32 {
        match self {
            Self::Round => std::f32::consts::FRAC_1_SQRT_2,
            Self::Bevel => font_face::bevel_diagonal(),
            Self::Miter => 1.,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Style {
    pub bold: bool,
    pub join: Join,
    outline: Option<egui::Stroke>,
    mark: Option<Color32>,
    italic: bool,
    underline: bool,
    strike: bool,
    color: Option<Color32>,
    size: Option<f32>,
    transparency: f32,
    caps: Option<Case>,
    reduced: bool,
    pub monospace: bool,
}

#[derive(Clone, Copy)]
enum Case {
    Upper,
    Lower,
    Small,
}

impl Style {
    pub fn outline(self, base: Color32, group: Tint) -> Option<egui::Stroke> {
        let mut stroke = self.outline?;
        let opacity = (1. - self.transparency) * f32::from(base.a()) / f32::from(u8::MAX);
        stroke.color = group.apply(stroke.color.gamma_multiply(opacity));
        (stroke.width > 0. && stroke.color.a() > 0).then_some(stroke)
    }
    pub fn format(self, size: f32, base: Color32, group: Tint) -> egui::TextFormat {
        let color = group.apply(self.color.map_or(base, |c| {
            c.gamma_multiply(f32::from(base.a()) / f32::from(u8::MAX))
        }));
        let color = color.gamma_multiply(1. - self.transparency);
        let mut size = self.size.unwrap_or(size);
        if self.reduced {
            size *= sentez_dom::gui::small_caps_scale();
        }
        let line = egui::Stroke::new(1.0_f32, color);
        egui::TextFormat {
            font_id: if self.monospace {
                FontId::monospace(size)
            } else {
                FontId::proportional(size)
            },
            color,
            background: self.mark.map_or(Color32::TRANSPARENT, |c| {
                group.apply(c.gamma_multiply(f32::from(base.a()) / f32::from(u8::MAX)))
            }),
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

fn attributes(mut attrs: &str, style: &mut Style, tag: &str) -> Option<()> {
    let mut join = Join::Round;
    let mut stroke = egui::Stroke::new(1.0_f32, Color32::BLACK);
    let mut opacity = 1.;
    while !attrs.trim().is_empty() {
        let (key, rest) = attrs.split_once('=')?;
        let rest = rest.trim_start();
        let quote = rest.chars().next()?;
        if !matches!(quote, '\'' | '"') {
            return None;
        }
        let (value, tail) = rest[1..].split_once(quote)?;
        if tag != "font" {
            match key.trim() {
                "color" => stroke.color = rgb(value)?,
                "thickness" if tag == "stroke" => {
                    stroke.width = value.parse().ok()?;
                    if !stroke.width.is_finite() {
                        return None;
                    }
                }
                "transparency" => {
                    let alpha = value.parse::<f32>().ok()?;
                    if !alpha.is_finite() {
                        return None;
                    }
                    opacity = 1. - alpha.clamp(0., 1.);
                }
                "joins" if tag == "stroke" => {
                    join = match value.trim().to_ascii_lowercase().as_str() {
                        "bevel" => Join::Bevel,
                        "miter" => Join::Miter,
                        _ => Join::Round,
                    };
                }
                _ => return None,
            }
            attrs = tail;
            continue;
        }
        match key.trim() {
            "color" => style.color = Some(rgb(value)?),
            "transparency" => {
                let alpha = value.parse::<f32>().ok()?;
                if !alpha.is_finite() {
                    return None;
                }
                style.transparency = alpha.clamp(0., 1.);
            }
            "weight" => {
                style.bold = matches!(
                    value,
                    "Bold" | "Heavy" | "ExtraBold" | "SemiBold" | "600" | "700" | "800" | "900"
                )
            }
            "face" => style.monospace = matches!(value, "Code" | "Monospace"),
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
    if tag == "mark" {
        style.mark = Some(stroke.color.gamma_multiply(opacity));
    } else if tag == "stroke" {
        stroke.color = stroke.color.gamma_multiply(opacity);
        style.outline = Some(stroke);
        style.join = join;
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
                if let Some(comment) = tail.strip_prefix("!--") {
                    input = comment.split_once("-->")?.1;
                    continue;
                }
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
                        "uppercase" => style.caps = Some(Case::Upper),
                        "lowercase" => style.caps = Some(Case::Lower),
                        "smallcaps" => style.caps = Some(Case::Small),
                        "i" => style.italic = true,
                        "b" => style.bold = true,
                        "u" => style.underline = true,
                        "s" => style.strike = true,
                        "font" | "stroke" | "mark" => attributes(attrs, &mut style, name)?,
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
        match style.caps {
            Some(Case::Upper) => self.append(&s.to_uppercase(), style),
            Some(Case::Lower) => self.append(&s.to_lowercase(), style),
            Some(Case::Small) => {
                let mut start = 0;
                let mut reduced = false;
                for (index, c) in s.char_indices() {
                    if c.is_lowercase() != reduced {
                        if start < index {
                            self.append(
                                &s[start..index].to_uppercase(),
                                Style { reduced, ..style },
                            );
                        }
                        start = index;
                        reduced = c.is_lowercase();
                    }
                }
                self.append(&s[start..].to_uppercase(), Style { reduced, ..style });
            }
            None => self.append(s, style),
        }
    }
    fn append(&mut self, s: &str, style: Style) {
        let start = self.text.len();
        self.text.push_str(s);
        self.spans.push((start..self.text.len(), style));
    }
}

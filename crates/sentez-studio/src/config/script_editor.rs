//! Script editor metrics (`data/config/studio/script_editor.toml`) and its UI strings.

use serde::Deserialize;

pub type Rgb = [u8; 3];

#[derive(Deserialize)]
pub struct Glyph {
    pub letter: String,
    pub color: Rgb,
}

#[derive(Deserialize)]
pub struct Glyphs {
    pub class_color: Rgb,
    pub local: Glyph,
    pub function: Glyph,
    pub property: Glyph,
    pub event: Glyph,
    pub enumeration: Glyph,
    pub global: Glyph,
    pub keyword: Glyph,
}

#[derive(Deserialize)]
pub struct Popup {
    pub max_rows: usize,
    pub width: f32,
    pub row_padding: f32,
    pub glyph_x: f32,
    pub label_x: f32,
    pub detail_right: f32,
    pub detail_max_chars: usize,
    pub tooltip_margin: f32,
    pub glyph: Glyphs,
}

#[derive(Deserialize)]
pub struct Find {
    pub regex: String,
    pub project: String,
    pub snippet: String,
    pub results_height: f32,
    pub margin: f32,
    pub field_width: f32,
    pub button_size: f32,
}

#[derive(Deserialize)]
pub struct Layout {
    pub line_extra: f32,
    pub gutter_pad: f32,
    pub content_width_pad: f32,
    pub content_height_pad: f32,
    pub scroll_margin_x: f32,
    pub gutter_hit_inset: f32,
    pub caret_repaint_ms: u64,
}

#[derive(Deserialize)]
pub struct Marks {
    pub size: [f32; 2],
    pub center: f32,
    pub match_color: Rgb,
    pub match_x: f32,
    pub cursor_gray: u8,
    pub cursor_x: f32,
    pub diagnostic_x: f32,
}

#[derive(Deserialize)]
pub struct View {
    pub squiggle_rise: f32,
    pub selection_color: [u8; 4],
    pub fold_pad_x: f32,
    pub fold_pad_y: f32,
    pub fold_width: f32,
    pub fold_height_trim: f32,
    pub fold_rounding: f32,
    pub fold_text_x: f32,
    pub marker_x: f32,
    pub marker_radius: f32,
    pub caret_width: f32,
    pub line_number_right: f32,
    pub fold_icon_right: f32,
    pub fold_icon_size: f32,
}

#[derive(Deserialize)]
pub struct Editing {
    pub use_tabs: bool,
    pub indent_width: usize,
    pub close_brackets: bool,
    pub close_quotes: bool,
    pub auto_end: bool,
    pub format_on_type: bool,
    pub clean_empty_line: bool,
    pub auto_parentheses: bool,
}

#[derive(Deserialize)]
pub struct ScriptEditor {
    pub snippets: std::collections::BTreeMap<String, String>,
    pub editing: Editing,
    pub popup: Popup,
    pub find: Find,
    pub layout: Layout,
    pub marks: Marks,
    pub view: View,
}

embedded_toml!(
    script_editor,
    ScriptEditor,
    "../../../../data/config/studio/script_editor.toml"
);

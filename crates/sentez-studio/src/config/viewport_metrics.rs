#[derive(serde::Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum GuiAction {
    Convert,
    Center,
    Fill,
    Forward,
    Backward,
    Duplicate,
    Delete,
}

#[derive(serde::Deserialize)]
pub struct GuiButton {
    pub action: GuiAction,
    pub icon: String,
    pub tip: String,
    pub label: String,
}

#[derive(serde::Deserialize)]
pub struct Ruler {
    pub line: super::Rgb,
    pub width: f32,
    pub dash: f32,
    pub gap: f32,
    pub minimum: f32,
    pub border: f32,
    pub font: f32,
    pub pad: [f32; 2],
    pub text: super::Rgb,
    pub background: Rgba,
    pub rounding: f32,
    pub readout_font: f32,
    pub readout_pad: [f32; 2],
    pub readout_bg: super::Rgb,
    pub readout_border: super::Rgb,
    pub offset: f32,
    pub position_separator: String,
    pub size_separator: String,
}
type Rgba = (u8, u8, u8, u8);
#[derive(serde::Deserialize)]
pub struct GuiBar {
    pub visible: bool,
    pub side: f32,
    pub gap: f32,
    pub padding: [f32; 2],
    pub margin: f32,
    pub below: f32,
    pub above: f32,
    pub rounding: f32,
    pub hover_rounding: f32,
    pub inset: f32,
    pub border_width: f32,
    pub background: Rgba,
    pub border: Rgba,
    pub hover: Rgba,
    pub danger_hover: Rgba,
    pub ink: super::Rgb,
    pub danger: super::Rgb,
    pub precision: f32,
    pub buttons: Vec<GuiButton>,
}

#[derive(serde::Deserialize)]
pub struct ViewportMetrics {
    pub ruler: Ruler,
    pub gui_bar: GuiBar,
    pub gui_handle_dark: super::Rgb,
    pub gui_handle_hot: super::Rgb,
    pub gui_handle_border: super::Rgb,
    pub gui_handle_round: f32,
    pub gui_handle_stroke: f32,
    pub gui_insert_gap: f32,
    pub gui_insert_width: f32,
    pub gui_anchor_hit: f32,
    pub gui_anchor_active: super::Rgb,
    pub gui_anchor_radius: f32,
    pub gui_anchor_ring: f32,
    pub gui_anchor_corner: f32,
    pub gui_anchor_precision: f32,
    pub gui_anchor_snap: f32,
    pub gui_snap_distance: f32,
    pub gui_snap_color: super::Rgb,
    pub gui_snap_width: f32,
    pub gui_handle_radius: f32,
    pub gui_hit_radius: f32,
    pub gui_scale_precision: f32,
    pub gui_scale_epsilon: f32,
    pub gui_parent_epsilon: f32,
    pub gui_nudge: f32,
    pub gui_fast_nudge: f32,
    pub gui_group_min: f32,
    pub gui_min_size: f32,
    pub parallel_epsilon: f32,
    pub min_extent: f32,
    pub min_scale: f32,
    pub arrow_scale: f32,
    pub guide_length: f32,
    pub readout_precision: f32,
    pub speed_epsilon: f32,
    pub contact_epsilon: f32,
    pub snap_travel_limit: f32,
    pub min_projection_depth: f32,
    pub focus_distance: f32,
    pub graph_padding_rows: f32,
    pub stats_alpha: u8,
    pub stats_gray: u8,
    pub stats_font: f32,
    pub stats_reserved_width: f32,
    pub warning_rgb: crate::config::Rgb,
    pub stats_padding_width: f32,
    pub stats_padding_height: f32,
    pub stats_margin: f32,
    pub stats_radius: f32,
    pub stats_text_x: f32,
    pub stats_text_y: f32,
    pub snap_distance_px: f32,
}

embedded_toml!(
    viewport_metrics,
    ViewportMetrics,
    "../../../../data/config/studio/viewport_metrics.toml"
);

#[test]
fn loads_viewport_metrics() {
    let v = viewport_metrics();
    assert!(v.min_extent > 0.0 && v.min_scale > 0.0);
    assert!(v.min_projection_depth > 0.0 && v.readout_precision > 0.0);
    assert!(v.speed_epsilon > 0.0 && v.contact_epsilon > 0.0);
}

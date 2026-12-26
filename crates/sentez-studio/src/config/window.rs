//! Metrics and labels of the Studio title bar.

use crate::config::Rgb;

#[derive(serde::Deserialize)]
pub struct WindowFrame {
    pub custom_frame: bool,
    pub caption_height: f32,
    pub button_width: f32,
    pub icon_side: f32,
    pub icon_stroke: f32,
    pub restore_offset: f32,
    pub resize_border: f32,
    pub margin: [f32; 2],
    pub menu_height: f32,
    pub menu_padding: f32,
    pub title_gap: f32,
    pub close_hover: Rgb,
    pub close_icon_hover: Rgb,
    pub minimize: String,
    pub maximize: String,
    pub restore: String,
    pub close: String,
    pub system_frame_setting: String,
    pub popout_rescue_offset: [f32; 2],
    pub parked_position: f32,
}

embedded_toml!(
    window,
    WindowFrame,
    "../../../../data/config/studio/window.toml"
);

use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Export {
    pub sample_hz: f32,
    pub loop_suffix: String,
    pub quantum: f32,
    pub epsilon: f32,
    pub min_frames: usize,
}

#[derive(Deserialize)]
pub struct Library {
    pub id_prefix: String,
    pub unknown_id_warning: String,
}

#[derive(Deserialize)]
pub struct Settings {
    pub default_fade: f32,
    pub max_wraps_per_step: u32,
    pub export: Export,
    pub library: Library,
}

pub static SETTINGS: LazyLock<Settings> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/config/animation.toml")).expect("animation settings")
});

use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Settings {
    pub default_fade: f32,
    pub max_wraps_per_step: u32,
}

pub static SETTINGS: LazyLock<Settings> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../data/config/animation.toml")).expect("animation settings")
});

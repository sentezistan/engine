//! Quality levels and atmosphere constants, all from `data/config/engine/render_quality.toml`.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct QualityLevel {
    pub name: String,
    pub msaa: u32,
    pub shadow_map: u32,
    pub shadow_filter: u32,
    pub ao_samples: u32,
    pub bloom: bool,
    pub anisotropy: u16,
}

#[derive(Deserialize, Clone, Debug)]
pub struct MeshDetail {
    pub cylinder_segments: usize,
    pub sphere_rings: usize,
    pub sphere_segments: usize,
}

/// Starting sizes of the shared skinning buffers; they grow on demand.
#[derive(Deserialize, Clone, Debug)]
pub struct Skinning {
    pub initial_palette_matrices: u64,
    pub initial_instances: u64,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Atmosphere {
    pub fog_density: f32,
    pub reference_density: f32,
    pub ray_strength: f32,
    pub exposure: f32,
    pub bloom_strength: f32,
    pub bloom_reference_height: f32,
    pub bloom_max_radius: f32,
    pub bloom_max_intensity: f32,
    pub focus_max_radius: f32,
    pub haze_start_studs: f32,
    pub haze_height_falloff: f32,
    pub haze_inscatter: f32,
    pub horizon_exponent: f32,
    pub tonemap_start: f32,
    pub tonemap_desaturation: f32,
    pub saturation: f32,
    pub contrast: f32,
    pub dither: f32,
    pub sunset_horizon: [f32; 3],
    pub sun_intensity: f32,
    pub sun_disc_cos: f32,
    pub gamma: f32,
    pub day_start: f32,
    pub day_end: f32,
    pub night_horizon_gain: f32,
    pub twilight_center: f32,
    pub twilight_width: f32,
    pub twilight_strength: f32,
    pub ground_dim: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Shadows {
    pub distance: f32,
    pub softness_studs: f32,
    pub max_radius_texels: f32,
    pub normal_bias_texels: f32,
    pub depth_bias: f32,
    pub max_plane_slope: f32,
    pub fade_start: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct AmbientOcclusion {
    pub radius_studs: f32,
    pub intensity: f32,
    pub bias: f32,
    pub max_radius_px: f32,
    pub depth_tolerance: f32,
    pub bright_limit: f32,
    pub ground_bounce: f32,
}

#[derive(Deserialize, Clone, Debug)]
pub struct RenderConfig {
    pub motion_scale: f32,
    pub software_motion_scale: f32,
    pub settle_ms: u64,
    pub switch_ms: u64,
    pub frame_latency: u32,
    pub viewport_max_pixels: u32,
    pub default: String,
    pub mesh: MeshDetail,
    pub skinning: Skinning,
    pub level: Vec<QualityLevel>,
    pub atmosphere: Atmosphere,
    pub shadows: Shadows,
    pub ambient_occlusion: AmbientOcclusion,
}

pub fn config() -> &'static RenderConfig {
    static C: OnceLock<RenderConfig> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!(
            "../../../../data/config/engine/render_quality.toml"
        ))
        .expect("render_quality.toml is valid")
    })
}

pub fn level(name: &str) -> Option<&'static QualityLevel> {
    config()
        .level
        .iter()
        .find(|l| l.name.eq_ignore_ascii_case(name))
}

pub fn default_level() -> &'static QualityLevel {
    let c = config();
    level(&c.default).unwrap_or(&c.level[0])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_level_exists_and_levels_are_ordered_by_cost() {
        assert_eq!(default_level().name, config().default);
        let l = &config().level;
        assert!(l.windows(2).all(|w| w[0].shadow_map <= w[1].shadow_map));
        assert!(l.iter().all(|q| [1, 4].contains(&q.msaa)));
    }
}

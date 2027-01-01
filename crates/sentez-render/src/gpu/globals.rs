//! Per-frame uniform block shared by every pass. Field meaning is documented in `shaders/globals.wgsl`.

use super::settings::{config, QualityLevel};
use crate::camera::Camera;
use crate::scene::{Air, Scene};
use crate::style::style;
use bytemuck::{Pod, Zeroable};
use sentez_types::glam::{Mat4, Vec3, Vec4};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable, Debug)]
pub struct Globals {
    pub view_proj: [[f32; 4]; 4],
    pub light_view_proj: [[f32; 4]; 4],
    pub inv_view_proj: [[f32; 4]; 4],
    pub eye: [f32; 4],
    pub to_sun: [f32; 4],
    pub sun_color: [f32; 4],
    pub sky_rotation: [[f32; 4]; 4],
    pub sky_zenith: [f32; 4],
    pub sky_horizon: [f32; 4],
    pub sky_ground: [f32; 4],
    pub ambient_sky: [f32; 4],
    pub ambient_ground: [f32; 4],
    pub shadow: [f32; 4],
    pub shadow2: [f32; 4],
    pub post: [f32; 4],
    pub viewport: [f32; 4],
    pub ao: [f32; 4],
    pub ao2: [f32; 4],
    pub grade: [f32; 4],
    pub haze: [f32; 4],
    pub tone: [f32; 4],
    pub focus: [f32; 4],
    pub air: [f32; 4],
    pub scatter: [f32; 4],
    pub decay: [f32; 4],
    pub rays: [f32; 4],
    pub celestial: [f32; 4],
    /// Selection outline colour (linear rgb, alpha = strength).
    pub sel_color: [f32; 4],
}

fn linear(c: [u8; 3]) -> Vec3 {
    Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32)
        .map(|v| (v / 255.0).powf(config().atmosphere.gamma))
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub struct SkyColors {
    pub zenith: Vec3,
    pub horizon: Vec3,
    pub ground: Vec3,
}

/// Day / twilight / night sky derived from the sun elevation.
pub fn sky_colors(to_sun: Vec3) -> SkyColors {
    let st = style();
    let atm = &config().atmosphere;
    let elevation = to_sun.y;
    let day = smooth(
        config().atmosphere.day_start,
        config().atmosphere.day_end,
        elevation,
    );
    let night = Vec3::from(st.render.night_sky);
    let zenith = night.lerp(linear(st.sky.top), day);
    let mut horizon = (night * atm.night_horizon_gain).lerp(linear(st.sky.bottom), day);
    let twilight =
        1.0 - ((elevation - atm.twilight_center).abs() / atm.twilight_width).clamp(0.0, 1.0);
    horizon = horizon.lerp(
        Vec3::from(atm.sunset_horizon),
        twilight * atm.twilight_strength,
    );
    SkyColors {
        zenith,
        horizon,
        ground: horizon * atm.ground_dim,
    }
}

pub struct FrameInputs<'a> {
    pub scene: &'a Scene,
    pub camera: &'a Camera,
    pub size: (u32, u32),
    pub level: &'a QualityLevel,
    pub light_matrix: Mat4,
    pub texel_world: f32,
    pub shadows: bool,
    /// Outline colour in sRGB 0..=1; `None` leaves the field at zero.
    pub outline: Option<[f32; 3]>,
}

pub fn view_proj(camera: &Camera, aspect: f32) -> Mat4 {
    let st = style();
    Mat4::perspective_infinite_reverse_rh(camera.fov_degrees.to_radians(), aspect, st.camera.near)
        * camera.view()
}

pub fn build(f: &FrameInputs) -> Globals {
    let st = style();
    let atm = &config().atmosphere;
    let sh = &config().shadows;
    let occlusion = &config().ambient_occlusion;
    let (w, h) = (f.size.0 as f32, f.size.1 as f32);
    let vp = view_proj(f.camera, w / h);
    let to_sun = (-f.scene.light_dir).normalize();
    let sky = sky_colors(to_sun);
    let day = f.scene.daylight;
    let env = f.scene.environment;
    let ambient_level =
        st.lighting.night_ambient + (st.lighting.ambient - st.lighting.night_ambient) * day;
    let sun = Vec3::from(st.render.sun_color) * (atm.sun_intensity * day * env.sunlight);
    let bloom = env.bloom.filter(|b| f.level.bloom && b.intensity > 0.0 && b.size > 0.0);
    let focus = env.focus.filter(|_| f.level.ao_samples > 0);
    let v4 = |v: Vec3, w: f32| Vec4::new(v.x, v.y, v.z, w).to_array();
    let tint = |v: Vec3| v.map(|x| x.powf(atm.gamma));
    let (air, scatter, decay) = match env.air {
        Air::Analytic => ([0.; 4], [0.; 4], [0.; 4]),
        Air::Fog { start, end, color } => (
            [1., start, end, 0.],
            v4(tint(color), 0.),
            [0.; 4],
        ),
        Air::Atmosphere { density, haze, glare, offset, color, decay } => (
            [2., density / atm.reference_density, haze, offset],
            v4(tint(color), glare),
            v4(tint(decay), density),
        ),
    };
    let rays = env.rays
        .filter(|r| f.level.ao_samples > 0 && r.intensity > 0. && day > 0.)
        .and_then(|r| {
            let clip = vp * to_sun.extend(0.);
            if clip.w <= 0. || clip.x.abs() > clip.w || clip.y.abs() > clip.w {
                return None;
            }
            Some([
                (1. + clip.x / clip.w) / 2.,
                (1. - clip.y / clip.w) / 2.,
                r.intensity * atm.ray_strength,
                r.spread,
            ])
        })
        .unwrap_or_default();
    Globals {
        air, scatter, decay, rays,
        view_proj: vp.to_cols_array_2d(),
        light_view_proj: f.light_matrix.to_cols_array_2d(),
        inv_view_proj: vp.inverse().to_cols_array_2d(),
        eye: v4(f.camera.eye, atm.fog_density),
        to_sun: v4(to_sun, day),
        sun_color: v4(sun, if f.shadows { 1.0 } else { 0.0 }),
        sky_rotation: f
            .scene
            .sky
            .map_or(Mat4::IDENTITY, |a| {
                Mat4::from_euler(
                    sentez_types::glam::EulerRot::YXZ,
                    a.y.to_radians(),
                    a.x.to_radians(),
                    a.z.to_radians(),
                )
                .transpose()
            })
            .to_cols_array_2d(),
        sky_zenith: v4(sky.zenith, f32::from(f.scene.sky.is_some())),
        sky_horizon: v4(sky.horizon, atm.sun_disc_cos),
        sky_ground: v4(sky.ground, st.render.sun_glow),
        ambient_sky: v4(Vec3::from(st.render.sky_ambient) * ambient_level * env.outdoor, 0.0),
        ambient_ground: v4(
            Vec3::from(st.render.ground_ambient) * ambient_level * env.ambient,
            occlusion.ground_bounce,
        ),
        shadow: [
            1.0 / f.level.shadow_map as f32,
            f.level.shadow_filter as f32,
            sh.normal_bias_texels,
            f.texel_world,
        ],
        shadow2: [
            sh.depth_bias,
            (sh.softness_studs / f.texel_world.max(f32::EPSILON)).min(sh.max_radius_texels),
            sh.fade_start,
            sh.max_plane_slope,
        ],
        post: [
            atm.exposure * env.exposure(),
            bloom.map_or(0., |b| b.intensity.min(atm.bloom_max_intensity) * atm.bloom_strength),
            bloom.map_or(0., |b| (b.size / atm.bloom_reference_height).min(atm.bloom_max_radius) * h),
            focus.map_or(0., |_| atm.focus_max_radius * h),
        ],
        viewport: [w, h, 1.0 / w, 1.0 / h],
        grade: [
            bloom.map_or(0., |b| b.threshold),
            atm.saturation,
            atm.contrast,
            atm.dither,
        ],
        haze: [
            atm.haze_start_studs,
            atm.haze_height_falloff,
            atm.haze_inscatter,
            atm.horizon_exponent,
        ],
        tone: [
            atm.tonemap_start,
            atm.tonemap_desaturation,
            env.diffuse,
            env.specular,
        ],
        ao: [
            f.level.ao_samples as f32,
            occlusion.radius_studs,
            occlusion.intensity,
            h / (2.0 * (f.camera.fov_degrees.to_radians() / 2.0).tan()),
        ],
        ao2: [
            occlusion.bias,
            occlusion.max_radius_px,
            occlusion.depth_tolerance,
            occlusion.bright_limit,
        ],
        focus: focus.map_or([0.; 4], |v| [v.distance, v.radius, v.near, v.far]),
        celestial: f.scene.sky_settings.celestial,
        sel_color: match f.outline {
            Some(c) => {
                let k = |v: f32| v.clamp(0.0, 1.0).powf(config().atmosphere.gamma);
                [k(c[0]), k(c[1]), k(c[2]), crate::style().selection.fill]
            }
            None => [0.0; 4],
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_is_darker_than_noon_and_dusk_is_warmer_at_the_horizon() {
        let noon = sky_colors(Vec3::Y);
        let night = sky_colors(-Vec3::Y);
        let dusk = sky_colors(Vec3::new(1.0, 0.04, 0.0).normalize());
        assert!(night.zenith.length() < noon.zenith.length() * 0.3);
        assert!(dusk.horizon.x / dusk.horizon.z > noon.horizon.x / noon.horizon.z);
    }

    #[test]
    fn globals_block_is_vec4_aligned() {
        assert_eq!(std::mem::size_of::<Globals>() % 16, 0);
    }
}

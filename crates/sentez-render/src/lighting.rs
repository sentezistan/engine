//! The `Lighting` service: sun direction, daylight and global shadows.

use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::names as n;

use crate::scene::Environment;

pub(crate) struct Sun {
    pub environment: Environment,
    pub to_sun: Vec3,
    pub daylight: f32,
    pub global_shadows: bool,
}

pub(crate) fn read(dm: &DataModel) -> Sun {
    let lighting = dm.find_service(n::Lighting);
    let effects = crate::post_effect::read(dm, lighting);
    let ambient = |key| {
        lighting.map_or(Vec3::ONE, |id| {
            crate::atmosphere::color(dm, id, key) / crate::style::style().lighting.reference_ambient
        })
    };
    let number = |key: &str| {
        lighting
            .and_then(|id| dm.property(id, key))
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
    };
    let clock = number(n::ClockTime).unwrap_or(14.0);
    let reference = crate::style::style().lighting.reference_brightness;
    let angle = (clock - 6.0) / 12.0 * std::f32::consts::PI; // sunrise 6h, noon 12h, sunset 18h
    let to_sun = Vec3::new(angle.cos() * 0.8, angle.sin(), 0.35).normalize();
    Sun {
        environment: Environment {
            sunlight: number(n::Brightness).unwrap_or(reference).max(0.0) / reference,
            bloom: effects.bloom,
            focus: effects.focus,
            rays: effects.rays,
            air: lighting.map_or(crate::scene::Air::Analytic, |id| {
                crate::atmosphere::read(dm, id)
            }),
            ambient: ambient(n::Ambient),
            outdoor: ambient(n::OutdoorAmbient),
            diffuse: number(n::EnvironmentDiffuseScale)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0),
            specular: number(n::EnvironmentSpecularScale)
                .unwrap_or(1.0)
                .clamp(0.0, 1.0),
            exposure_ev: number(n::ExposureCompensation).unwrap_or_default(),
        },
        to_sun,
        daylight: angle.sin().clamp(0.0, 1.0),
        global_shadows: lighting
            .and_then(|id| dm.property(id, sentez_types::names::GlobalShadows))
            .and_then(|v| v.as_bool())
            .unwrap_or_default(),
    }
}

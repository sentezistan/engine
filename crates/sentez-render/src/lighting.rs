//! The `Lighting` service: sun direction, daylight and global shadows.

use sentez_dom::DataModel;
use sentez_types::glam::Vec3;

pub(crate) struct Sun {
    pub to_sun: Vec3,
    pub daylight: f32,
    pub global_shadows: bool,
}

pub(crate) fn read(dm: &DataModel) -> Sun {
    let clock = dm
        .find_service(sentez_types::names::Lighting)
        .and_then(|l| dm.property(l, sentez_types::names::ClockTime))
        .and_then(|v| v.as_f64())
        .unwrap_or(14.0) as f32;
    let angle = (clock - 6.0) / 12.0 * std::f32::consts::PI; // sunrise 6h, noon 12h, sunset 18h
    let to_sun = Vec3::new(angle.cos() * 0.8, angle.sin(), 0.35).normalize();
    Sun {
        to_sun,
        daylight: angle.sin().clamp(0.0, 1.0),
        global_shadows: dm
            .find_service(sentez_types::names::Lighting)
            .and_then(|id| dm.property(id, sentez_types::names::GlobalShadows))
            .and_then(|v| v.as_bool())
            .unwrap_or_default(),
    }
}

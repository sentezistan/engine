//! Scene air settings. A direct Atmosphere child takes precedence over legacy fog.

use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{names as n, InstanceId};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Air {
    Analytic,
    Fog {
        start: f32,
        end: f32,
        color: Vec3,
    },
    Atmosphere {
        density: f32,
        offset: f32,
        haze: f32,
        glare: f32,
        color: Vec3,
        decay: Vec3,
    },
}

pub(crate) fn color(dm: &DataModel, id: InstanceId, key: &str) -> Vec3 {
    let Some(c) = dm.property(id, key).and_then(|v| v.as_color3()) else {
        return Vec3::ZERO;
    };
    Vec3::new(c.r, c.g, c.b).clamp(Vec3::ZERO, Vec3::ONE)
}

pub(crate) fn read(dm: &DataModel, lighting: InstanceId) -> Air {
    let value = |id, key| {
        dm.property(id, key)
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or_default()
            .max(0.)
    };
    if let Some(&id) = dm
        .children(lighting)
        .iter()
        .rev()
        .find(|&&id| dm.class(id) == Some(n::Atmosphere))
    {
        let cap = crate::style::style().lighting.scatter_limit;
        Air::Atmosphere {
            density: value(id, n::Density).min(1.),
            offset: value(id, n::Offset).min(1.),
            haze: value(id, n::Haze).min(cap),
            glare: value(id, n::Glare).min(cap),
            color: color(dm, id, n::Color),
            decay: color(dm, id, n::Decay),
        }
    } else {
        let start = value(lighting, n::FogStart);
        Air::Fog {
            start,
            end: value(lighting, n::FogEnd).max(start),
            color: color(dm, lighting, n::FogColor),
        }
    }
}

impl Air {
    pub(crate) fn hash_into(self, state: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        std::mem::discriminant(&self).hash(state);
        match self {
            Self::Analytic => {}
            Self::Fog { start, end, color } => {
                [start, end].map(f32::to_bits).hash(state);
                color.to_array().map(f32::to_bits).hash(state);
            }
            Self::Atmosphere {
                density,
                offset,
                haze,
                glare,
                color,
                decay,
            } => {
                [density, offset, haze, glare].map(f32::to_bits).hash(state);
                for tint in [color, decay] {
                    tint.to_array().map(f32::to_bits).hash(state);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;

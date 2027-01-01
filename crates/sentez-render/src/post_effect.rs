//! Resolve the first enabled effect of each kind in Lighting child order.
use crate::scene::{Bloom, Focus, SunRays};
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId};

#[derive(Default)]
pub(crate) struct Effects {
    pub bloom: Option<Bloom>,
    pub focus: Option<Focus>,
    pub rays: Option<SunRays>,
}

pub(crate) fn read(dm: &DataModel, lighting: Option<InstanceId>) -> Effects {
    let mut effects = Effects::default();
    let Some(lighting) = lighting else {
        return effects;
    };
    for &id in dm.children(lighting) {
        let class = dm.class(id);
        if !matches!(
            class,
            Some(n::BloomEffect | n::DepthOfFieldEffect | n::SunRaysEffect)
        ) || !dm
            .property(id, n::Enabled)
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
        {
            continue;
        }
        let number = |name: &str| {
            dm.property(id, name)
                .and_then(|v| v.as_f64())
                .map(|v| v as f32)
                .filter(|v| v.is_finite())
                .unwrap_or_default()
                .max(0.0)
        };
        match class {
            Some(n::BloomEffect) if effects.bloom.is_none() => {
                effects.bloom = Some(Bloom {
                    intensity: number(n::Intensity),
                    size: number(n::Size),
                    threshold: number(n::Threshold),
                });
            }
            Some(n::DepthOfFieldEffect) if effects.focus.is_none() => {
                effects.focus = Some(Focus {
                    distance: number(n::FocusDistance),
                    radius: number(n::InFocusRadius),
                    near: number(n::NearIntensity).min(1.0),
                    far: number(n::FarIntensity).min(1.0),
                });
            }
            Some(n::SunRaysEffect) if effects.rays.is_none() => {
                effects.rays = Some(SunRays {
                    intensity: number(n::Intensity).min(1.0),
                    spread: number(n::Spread).min(1.0),
                });
            }
            _ => {}
        }
        if effects.bloom.is_some() && effects.focus.is_some() && effects.rays.is_some() {
            break;
        }
    }
    effects
}

#[cfg(test)]
mod tests;

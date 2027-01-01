//! Resolve the first enabled effect of each kind in Lighting child order.
use crate::scene::{Bloom, Focus};
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId};

pub(crate) fn read(dm: &DataModel, lighting: Option<InstanceId>) -> (Option<Bloom>, Option<Focus>) {
    let Some(lighting) = lighting else {
        return (None, None);
    };
    let mut bloom = None;
    let mut focus = None;
    for &id in dm.children(lighting) {
        let class = dm.class(id);
        if !matches!(class, Some(n::BloomEffect | n::DepthOfFieldEffect))
            || !dm.property(id, n::Enabled).and_then(|v| v.as_bool()).unwrap_or(false)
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
            Some(n::BloomEffect) if bloom.is_none() => {
                bloom = Some(Bloom {
                    intensity: number(n::Intensity),
                    size: number(n::Size),
                    threshold: number(n::Threshold),
                });
            }
            Some(n::DepthOfFieldEffect) if focus.is_none() => {
                focus = Some(Focus {
                    distance: number(n::FocusDistance),
                    radius: number(n::InFocusRadius),
                    near: number(n::NearIntensity).min(1.0),
                    far: number(n::FarIntensity).min(1.0),
                });
            }
            _ => {}
        }
        if bloom.is_some() && focus.is_some() {
            break;
        }
    }
    (bloom, focus)
}

#[cfg(test)]
mod tests;

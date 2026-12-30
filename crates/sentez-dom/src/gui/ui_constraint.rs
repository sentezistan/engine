//! Resolve constraints before placement so anchors and layout siblings see the final size.
use super::*;

pub(super) fn constrain(
    dm: &DataModel,
    id: InstanceId,
    mut size: Vector2,
    parent: Vector2,
) -> Vector2 {
    if dm.children(id).is_empty() {
        return size;
    }
    if let Some(c) = dm.find_first_child_of_class(id, names::UISizeConstraint) {
        if let (Some(Variant::Vector2(min)), Some(Variant::Vector2(max))) = (
            dm.property(c, names::MinSize),
            dm.property(c, names::MaxSize),
        ) {
            if min.x <= max.x && min.y <= max.y {
                size.x = size.x.clamp(min.x, max.x).max(0.);
                size.y = size.y.clamp(min.y, max.y).max(0.);
            }
        }
    }
    let Some(c) = dm.find_first_child_of_class(id, names::UIAspectRatioConstraint) else {
        return size;
    };
    let Some(ratio) = dm
        .property(c, names::AspectRatio)
        .and_then(|v| v.as_f64())
        .map(|v| v as f32)
        .filter(|v| v.is_finite() && *v > 0.)
    else {
        return size;
    };
    if enum_name(dm, c, names::AspectType, names::AspectType) == Some("ScaleWithParentSize") {
        if enum_name(dm, c, names::DominantAxis, names::DominantAxis) == Some("Height") {
            size.x = size.y * ratio;
        } else {
            size.y = size.x / ratio;
        }
        if parent.x > 0. {
            size.x = size.x.min(parent.x);
        }
        if parent.y > 0. {
            size.y = size.y.min(parent.y);
        }
    }
    if size.x > size.y * ratio {
        size.x = size.y * ratio;
    } else {
        size.y = size.x / ratio;
    }
    size
}

/// Integer font bounds shared by text drawing and editing.
pub fn text_size_bounds(dm: &DataModel, id: InstanceId) -> (u16, u16) {
    let cap = text_size_cap();
    let Some(c) = dm.find_first_child_of_class(id, names::UITextSizeConstraint) else {
        return (1, cap);
    };
    let min = integer(dm, c, names::MinTextSize).clamp(1, i64::from(cap)) as u16;
    let max = integer(dm, c, names::MaxTextSize).clamp(i64::from(min), i64::from(cap)) as u16;
    (min, max)
}

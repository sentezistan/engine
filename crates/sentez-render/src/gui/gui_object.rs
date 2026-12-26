//! Colour and alignment properties shared by the `GuiObject` classes.

use super::*;

pub(super) fn color(dm: &DataModel, id: InstanceId, color: &str, transparency: &str) -> Color32 {
    let [r, g, b] = dm
        .property(id, color)
        .and_then(|v| v.as_color3())
        .unwrap_or_default()
        .to_rgb8();
    let transparency = dm
        .property(id, transparency)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    Color32::from_rgb(r, g, b).gamma_multiply((1.0 - transparency).clamp(0.0, 1.0))
}

pub(super) fn alignment(
    dm: &DataModel,
    id: InstanceId,
    property: &str,
    enumeration: &str,
) -> Align {
    let name = dm
        .property(id, property)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info(enumeration)?.by_value(v))
        .map(|item| item.name.as_str());
    match name {
        Some("Left" | "Top") => Align::Min,
        Some("Right" | "Bottom") => Align::Max,
        _ => Align::Center,
    }
}

/// Position of the alignment anchor between `low` and `high`.
pub(super) fn along(align: Align, low: f32, high: f32) -> f32 {
    match align {
        Align::Min => low,
        Align::Center => (low + high) / 2.0,
        Align::Max => high,
    }
}

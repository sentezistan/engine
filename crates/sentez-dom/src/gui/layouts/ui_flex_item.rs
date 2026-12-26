//! `UIFlexItem`: how one list item grows, shrinks and aligns.

use super::*;

/// Grow ratio, shrink ratio and line alignment of `id`; `fill` is the layout's default.
pub(super) fn flex_item(dm: &DataModel, id: InstanceId, fill: bool) -> (f32, f32, Option<String>) {
    let default = if fill { (1., 1.) } else { (0., 0.) };
    let Some(item) = dm.find_first_child_of_class(id, names::UIFlexItem) else {
        return (default.0, default.1, None);
    };
    let ratio = |name| {
        dm.property(item, name)
            .and_then(|v| v.as_f64())
            .unwrap_or_default()
            .max(0.) as f32
    };
    let (grow, shrink) = match enum_name(dm, item, names::FlexMode, "UIFlexMode") {
        Some("Grow") => (1., 0.),
        Some("Shrink") => (0., 1.),
        Some("Fill") => (1., 1.),
        Some("Custom") => (ratio(names::GrowRatio), ratio(names::ShrinkRatio)),
        _ => default,
    };
    let line = enum_name(dm, item, names::ItemLineAlignment, "ItemLineAlignment")
        .filter(|&n| n != "Automatic")
        .map(str::to_owned);
    (grow, shrink, line)
}

//! Property readers and tree search shared by the GUI classes.

use super::*;

/// Nearest descendants of `parent` that are a `class`, looking through folders and the like.
pub(super) fn collect(dm: &DataModel, parent: InstanceId, class: &str, out: &mut Vec<InstanceId>) {
    for &child in dm.children(parent) {
        if dm.is_a(child, class) {
            out.push(child);
        } else if !dm.is_a(child, names::LayerCollector) {
            collect(dm, child, class, out);
        }
    }
}

pub(super) fn integer(dm: &DataModel, id: InstanceId, name: &str) -> i64 {
    dm.property(id, name)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as i64
}

pub(super) fn flag(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    dm.property(id, name)
        .and_then(|v| v.as_bool())
        .unwrap_or_default()
}

pub(super) fn udim2(dm: &DataModel, id: InstanceId, name: &str) -> UDim2 {
    match dm.property(id, name) {
        Some(Variant::UDim2(v)) => v,
        _ => UDim2::default(),
    }
}

pub(super) fn enum_name<'a>(
    dm: &'a DataModel,
    id: InstanceId,
    property: &str,
    enumeration: &str,
) -> Option<&'a str> {
    let value = dm.property(id, property)?.as_enum_value()?;
    let item = dm.db().enum_info(enumeration)?.by_value(value)?;
    Some(item.name.as_str())
}

pub(super) fn udim(dm: &DataModel, id: InstanceId, name: &str, space: f32) -> f32 {
    match dm.property(id, name) {
        Some(Variant::UDim(v)) => v.scale * space + v.offset as f32,
        _ => 0.,
    }
}

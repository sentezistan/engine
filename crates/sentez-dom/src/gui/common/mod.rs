//! Property readers and rectangle math shared by the GUI classes.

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

pub(super) fn intersect(a: Rect, b: Rect) -> Rect {
    let min = Vector2::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y));
    let max = Vector2::new(a.max.x.min(b.max.x), a.max.y.min(b.max.y));
    Rect::new(min, Vector2::new(max.x.max(min.x), max.y.max(min.y)))
}

pub(super) fn extent(r: Rect) -> Vector2 {
    Vector2::new(r.max.x - r.min.x, r.max.y - r.min.y)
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

pub(super) fn contains(r: Rect, point: Vector2) -> bool {
    point.x >= r.min.x && point.x < r.max.x && point.y >= r.min.y && point.y < r.max.y
}

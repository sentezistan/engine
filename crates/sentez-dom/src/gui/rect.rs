//! Rectangle math shared by the GUI classes.

use super::*;

pub(super) fn intersect(a: Rect, b: Rect) -> Rect {
    let min = Vector2::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y));
    let max = Vector2::new(a.max.x.min(b.max.x), a.max.y.min(b.max.y));
    Rect::new(min, Vector2::new(max.x.max(min.x), max.y.max(min.y)))
}

pub(super) fn extent(r: Rect) -> Vector2 {
    Vector2::new(r.max.x - r.min.x, r.max.y - r.min.y)
}

pub(super) fn contains(r: Rect, point: Vector2) -> bool {
    point.x >= r.min.x && point.x < r.max.x && point.y >= r.min.y && point.y < r.max.y
}

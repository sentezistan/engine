//! `GuiObject`: placement and hit testing.

use super::*;

/// Position and size are relative to the parent; `AnchorPoint` picks the point of the element
/// that lands on the position.
pub(super) fn place(
    dm: &DataModel,
    id: InstanceId,
    parent: Rect,
    preview: Option<Placement>,
) -> Rect {
    let attr = |name| match preview.filter(|p| p.id == id) {
        Some(p) if name == names::Size => p.size,
        Some(p) => p.position,
        None => udim2(dm, id, name),
    };
    let space = Vector2::new(parent.max.x - parent.min.x, parent.max.y - parent.min.y);
    let size = attr(names::Size).resolve(space);
    let size = Vector2::new(size.x.max(0.0), size.y.max(0.0));
    let at = attr(names::Position).resolve(space);
    let anchor = match dm.property(id, names::AnchorPoint) {
        Some(Variant::Vector2(v)) => v,
        _ => Vector2::ZERO,
    };
    let min = Vector2::new(
        parent.min.x + at.x - anchor.x * size.x,
        parent.min.y + at.y - anchor.y * size.y,
    );
    Rect::new(min, Vector2::new(min.x + size.x, min.y + size.y))
}

#[derive(Clone, Copy)]
pub struct Placement {
    pub id: InstanceId,
    pub position: UDim2,
    pub size: UDim2,
}

/// The topmost element under `point`, honouring clipping.
pub fn hit(elements: &[Element], point: Vector2) -> Option<InstanceId> {
    elements
        .iter()
        .rev()
        .find(|e| {
            contains(e.rect, point)
                && contains(e.clip, point)
                && e.masks.iter().all(|m| m.contains(point))
        })
        .map(|e| e.id)
}

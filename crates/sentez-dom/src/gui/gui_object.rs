//! `GuiObject`: placement and hit testing.

use super::*;

/// SizeConstraint changes the scale basis of Size only. Position keeps both parent axes.
pub fn size_basis(dm: &DataModel, id: InstanceId, parent: Vector2) -> Vector2 {
    match enum_name(dm, id, names::SizeConstraint, names::SizeConstraint) {
        Some("RelativeXX") => Vector2::new(parent.x, parent.x),
        Some("RelativeYY") => Vector2::new(parent.y, parent.y),
        _ => parent,
    }
}

/// Position and size are relative to the parent; `AnchorPoint` picks the point of the element
/// that lands on the position.
pub(super) fn place(dm: &DataModel, id: InstanceId, parent: Rect, sizing: &Sizing<'_>) -> Rect {
    let placement = sizing.preview.iter().find(|p| p.id == id);
    let attr = |name| match placement {
        Some(p) if name == names::Size => p.size,
        Some(p) => p.position,
        None => udim2(dm, id, name),
    };
    let space = Vector2::new(parent.max.x - parent.min.x, parent.max.y - parent.min.y);
    let size = attr(names::Size).resolve(size_basis(dm, id, space));
    let size = Vector2::new(size.x.max(0.0), size.y.max(0.0));
    let size = constrain(dm, id, sizing.resolve(dm, id, size), space);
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

#[derive(Clone, Copy, PartialEq)]
pub struct Placement {
    pub id: InstanceId,
    pub position: UDim2,
    pub size: UDim2,
}

impl Element {
    /// Shared hit region for Studio selection and runtime input.
    pub fn covers(&self, point: Vector2) -> bool {
        contains(self.rect, point)
            && contains(self.clip, point)
            && self.masks.iter().all(|mask| mask.contains(point))
    }
}

/// The topmost element under the pointer, honouring clipping.
pub fn hit(elements: &[Element], point: Vector2) -> Option<InstanceId> {
    elements
        .iter()
        .rev()
        .find(|e| e.covers(point))
        .map(|e| e.id)
}

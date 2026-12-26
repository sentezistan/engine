//! `UIPadding`: the inner frame of a container.

use super::*;

/// The frame children are laid out in once the parent's `UIPadding` is taken off.
pub(super) fn padded(dm: &DataModel, parent: InstanceId, frame: Rect) -> Rect {
    let Some(pad) = dm.find_first_child_of_class(parent, names::UIPadding) else {
        return frame;
    };
    let size = extent(frame);
    let min = Vector2::new(
        frame.min.x + udim(dm, pad, names::PaddingLeft, size.x),
        frame.min.y + udim(dm, pad, names::PaddingTop, size.y),
    );
    let max = Vector2::new(
        frame.max.x - udim(dm, pad, names::PaddingRight, size.x),
        frame.max.y - udim(dm, pad, names::PaddingBottom, size.y),
    );
    Rect::new(min, Vector2::new(max.x.max(min.x), max.y.max(min.y)))
}

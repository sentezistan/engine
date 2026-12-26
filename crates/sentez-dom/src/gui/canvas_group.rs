//! `CanvasGroup`: cuts its descendants to its own rounded outline.

use super::*;

/// The outline this group cuts with; `None` for square corners, which plain clipping covers.
pub(super) fn mask(element: &Element) -> Option<Mask> {
    element.radius.iter().any(|&r| r > 0.).then_some(Mask {
        rect: element.rect,
        radius: element.radius,
    })
}

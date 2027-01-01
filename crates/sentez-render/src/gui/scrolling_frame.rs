//! `ScrollingFrame` scroll bars.

use super::*;

pub(super) fn scroll_bars(
    painter: &Painter,
    dm: &DataModel,
    e: &Element,
    bounds: Rect,
    group: Tint,
) {
    let Some(scroll) = e.scroll else {
        return;
    };
    let size = Vector2::new(bounds.width(), bounds.height());
    let thumbs = scroll.thumbs(size);
    if thumbs == [None, None] {
        return;
    }
    let tint = group.apply(color(
        dm,
        e.id,
        names::ScrollBarImageColor3,
        names::ScrollBarImageTransparency,
    ));
    if tint.a() == 0 {
        return;
    }
    for thumb in thumbs.into_iter().flatten() {
        let rect = screen_rect(thumb, bounds.min.to_vec2());
        painter.rect_filled(rect, rect.width().min(rect.height()) / 2., tint);
    }
}

//! ScrollingFrame layout shared by rendering, published properties and pointer input.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    pub canvas: Vector2,
    pub window: Vector2,
    pub room: Vector2,
    pub(super) basis: Vector2,
    /// The effective offset is clamped without rewriting the requested property.
    pub position: Vector2,
}

fn inset(dm: &DataModel, id: InstanceId, key: &str, shown: bool, gutter: f32) -> f32 {
    match enum_name(dm, id, key, "ScrollBarInset") {
        Some("Always") => gutter,
        Some("ScrollBar") if shown => gutter,
        _ => 0.,
    }
}

impl Walk<'_> {
    fn measure_canvas(&self, id: InstanceId, basis: Vector2) -> Vector2 {
        let mut dry = Walk {
            measured: Some(Vector2::ZERO),
            preview: self.preview,
            dm: self.dm,
            sibling: self.sibling,
            out: Vec::new(),
            hidden: false,
            invisible: false,
            masks: Default::default(),
        };
        let frame = Rect::new(Vector2::ZERO, basis);
        dry.children(id, frame, frame);
        dry.measured.unwrap_or_default()
    }

    pub(super) fn scrolling(&self, id: InstanceId, rect: Rect, parent: Vector2) -> Scroll {
        let dm = self.dm;
        let size = extent(rect);
        let mut raw = udim2(dm, id, names::CanvasSize).resolve(parent);
        let auto =
            enum_name(dm, id, names::AutomaticCanvasSize, names::AutomaticSize).unwrap_or_default();
        let (auto_x, auto_y) = (auto.contains('X'), auto.contains('Y'));
        let direction = enum_name(dm, id, names::ScrollingDirection, names::ScrollingDirection);
        let (can_x, can_y) = (direction != Some("Y"), direction != Some("X"));
        let thickness = integer(dm, id, names::ScrollBarThickness).max(0) as f32;
        let gutter = if thickness > 0. {
            thickness + integer(dm, id, names::BorderSizePixel).max(0) as f32
        } else {
            0.
        };
        let basis_for = |available: Vector2, canvas: Vector2| {
            Vector2::new(
                if auto_x {
                    available.x
                } else {
                    canvas.x.max(available.x)
                },
                if auto_y {
                    available.y
                } else {
                    canvas.y.max(available.y)
                },
            )
        };
        let measure = |basis, raw: &mut Vector2| {
            let held = self.measure_canvas(id, basis);
            if auto_x {
                raw.x = raw.x.max(held.x);
            }
            if auto_y {
                raw.y = raw.y.max(held.y);
            }
        };
        if auto_x || auto_y {
            measure(basis_for(size, raw), &mut raw);
        }
        let mut vertical = can_y && raw.y > size.y;
        let mut horizontal = can_x && raw.x > size.x;
        horizontal |= vertical && can_x && raw.x >= size.x - gutter;
        vertical |= horizontal && can_y && raw.y >= size.y - gutter;
        let window = Vector2::new(
            if vertical {
                (size.x - gutter).max(0.)
            } else {
                size.x
            },
            if horizontal {
                (size.y - gutter).max(0.)
            } else {
                size.y
            },
        );
        let available = Vector2::new(
            (size.x - inset(dm, id, names::VerticalScrollBarInset, vertical, gutter)).max(0.),
            (size.y - inset(dm, id, names::HorizontalScrollBarInset, horizontal, gutter)).max(0.),
        );
        if (auto_x || auto_y) && available != size {
            measure(basis_for(available, raw), &mut raw);
        }
        let canvas = Vector2::new(raw.x.max(available.x), raw.y.max(available.y));
        let room = Vector2::new(
            if horizontal {
                (canvas.x - window.x).max(0.)
            } else {
                0.
            },
            if vertical {
                (canvas.y - window.y).max(0.)
            } else {
                0.
            },
        );
        let at = match dm.property(id, names::CanvasPosition) {
            Some(Variant::Vector2(v)) => v,
            _ => Vector2::ZERO,
        };
        Scroll {
            canvas,
            window,
            room,
            basis: basis_for(available, canvas),
            position: Vector2::new(at.x.clamp(0., room.x), at.y.clamp(0., room.y)),
        }
    }
}

pub(super) fn accepts_input(dm: &DataModel, e: &Element, point: Vector2) -> bool {
    contains(e.rect, point)
        && contains(e.clip, point)
        && e.masks.iter().all(|mask| mask.contains(point))
        && flag(dm, e.id, names::ScrollingEnabled)
}

/// A wheel event at the end of a nested canvas can still move its parent.
pub fn scroll(dm: &mut DataModel, elements: &[Element], point: Vector2, delta: Vector2) -> bool {
    let mut child = None;
    for e in elements.iter().rev() {
        let Some(s) = e.scroll else { continue };
        if !accepts_input(dm, e, point) || child.is_some_and(|id| !dm.is_descendant_of(id, e.id)) {
            continue;
        }
        child = Some(e.id);
        let dx = if s.room.y <= 0. && delta.x == 0. {
            delta.y
        } else {
            delta.x
        };
        let next = Vector2::new(
            (s.position.x + dx).clamp(0., s.room.x),
            (s.position.y + delta.y).clamp(0., s.room.y),
        );
        if next != s.position {
            return dm
                .set_property(e.id, names::CanvasPosition, Variant::Vector2(next))
                .is_ok();
        }
    }
    false
}

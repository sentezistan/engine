//! `ScrollingFrame`: canvas size, offset and scrolling.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    pub canvas: Vector2,
    /// `CanvasPosition` held inside the canvas; the property itself is left as written.
    pub position: Vector2,
}

impl Walk<'_> {
    pub(super) fn scrolling(&self, id: InstanceId, window: Rect) -> Scroll {
        let dm = self.dm;
        let size = extent(window);
        let wanted = udim2(dm, id, names::CanvasSize).resolve(size);
        let mut canvas = Vector2::new(wanted.x.max(size.x), wanted.y.max(size.y));
        let automatic = enum_name(dm, id, names::AutomaticCanvasSize, "AutomaticSize");
        if let Some(axes @ ("X" | "Y" | "XY")) = automatic {
            let mut dry = Walk {
                preview: self.preview,
                dm,
                sibling: true,
                out: Vec::new(),
                hidden: false,
                invisible: false,
                masks: Default::default(),
            };
            let inner = Rect::new(
                window.min,
                Vector2::new(window.min.x + canvas.x, window.min.y + canvas.y),
            );
            dry.children(id, inner, inner);
            for (_, _, e) in &dry.out {
                if axes.contains('X') {
                    canvas.x = canvas.x.max(e.rect.max.x - window.min.x);
                }
                if axes.contains('Y') {
                    canvas.y = canvas.y.max(e.rect.max.y - window.min.y);
                }
            }
        }
        let at = match dm.property(id, names::CanvasPosition) {
            Some(Variant::Vector2(v)) => v,
            _ => Vector2::ZERO,
        };
        Scroll {
            canvas,
            position: Vector2::new(
                at.x.min(canvas.x - size.x).max(0.),
                at.y.min(canvas.y - size.y).max(0.),
            ),
        }
    }
}

/// Turns the topmost scrollable frame under `point` by `delta` pixels.
pub fn scroll(dm: &mut DataModel, elements: &[Element], point: Vector2, delta: Vector2) -> bool {
    let found = elements.iter().rev().find_map(|e| {
        let s = e.scroll?;
        let size = extent(e.rect);
        let room = Vector2::new(s.canvas.x - size.x, s.canvas.y - size.y);
        (contains(e.rect, point)
            && contains(e.clip, point)
            && flag(dm, e.id, names::ScrollingEnabled)
            && (room.x > 0. || room.y > 0.))
            .then_some((e.id, s, room))
    });
    let Some((id, s, room)) = found else {
        return false;
    };
    // A frame that can only move sideways takes the plain wheel.
    let delta = if room.y <= 0. && delta.x == 0. {
        Vector2::new(delta.y, 0.)
    } else {
        delta
    };
    let next = Vector2::new(
        (s.position.x + delta.x).min(room.x).max(0.),
        (s.position.y + delta.y).min(room.y).max(0.),
    );
    next != s.position
        && dm
            .set_property(id, names::CanvasPosition, Variant::Vector2(next))
            .is_ok()
}

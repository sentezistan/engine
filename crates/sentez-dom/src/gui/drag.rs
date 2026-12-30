//! Scrolling a frame by dragging its bar thumb or its content.

use super::{scrolling_frame::accepts_input, settings, Element, Scroll};
use crate::DataModel;
use sentez_types::{names, InstanceId, Variant, Vector2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub id: InstanceId,
    start: Vector2,
    scroll: Scroll,
    /// The bar axes the press landed on; neither means the content itself.
    bar: (bool, bool),
    active: bool,
}

/// The drag a press at `point` would start on the topmost scrollable frame under it.
pub fn drag_start(dm: &DataModel, elements: &[Element], point: Vector2) -> Option<Drag> {
    elements.iter().rev().find_map(|e| {
        let scroll = e.scroll?;
        let room = (scroll.room.x > 0., scroll.room.y > 0.);
        if !(accepts_input(dm, e, point) && (room.0 || room.1)) {
            return None;
        }
        let thickness = dm
            .property(e.id, names::ScrollBarThickness)
            .and_then(|v| v.as_f64())
            .unwrap_or_default() as f32;
        let vertical = room.1 && point.x >= e.rect.max.x - thickness;
        let bar = (
            !vertical && room.0 && point.y >= e.rect.max.y - thickness,
            vertical,
        );
        Some(Drag {
            id: e.id,
            start: point,
            scroll,
            bar,
            active: bar.0 || bar.1,
        })
    })
}

impl Drag {
    /// Moves the canvas to follow the pointer. Returns whether the press has become a scroll.
    pub fn update(&mut self, dm: &mut DataModel, point: Vector2) -> bool {
        let moved = Vector2::new(point.x - self.start.x, point.y - self.start.y);
        let room = self.scroll.room;
        let bar = self.bar.0 || self.bar.1;
        if !self.active {
            let far = settings().gui.drag_scroll;
            let along = |d: f32, room: f32| if room > 0. { d.abs() } else { 0. };
            self.active = along(moved.x, room.x).max(along(moved.y, room.y)) > far;
        }
        if !self.active {
            return false;
        }
        let step = |moved: f32, canvas: f32, size: f32, on: bool| {
            if !bar {
                -moved
            } else if on {
                moved * canvas / size.max(1.)
            } else {
                0.
            }
        };
        let dx = step(
            moved.x,
            self.scroll.canvas.x,
            self.scroll.window.x,
            self.bar.0,
        );
        let dy = step(
            moved.y,
            self.scroll.canvas.y,
            self.scroll.window.y,
            self.bar.1,
        );
        let next = Variant::Vector2(Vector2::new(
            (self.scroll.position.x + dx).min(room.x).max(0.),
            (self.scroll.position.y + dy).min(room.y).max(0.),
        ));
        if dm.exists(self.id) && dm.property(self.id, names::CanvasPosition) != Some(next.clone()) {
            // The target is a ScrollingFrame, which declares the member.
            let _ = dm.set_property(self.id, names::CanvasPosition, next);
        }
        true
    }
}

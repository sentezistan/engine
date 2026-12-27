//! Screen GUI layout: one uncached pass from the DataModel to rectangles in paint order.
//! Painting and hit testing read the same list.

mod drag;
mod layouts;
pub use drag::{drag_start, Drag};
pub use layouts::list_horizontal;

use crate::DataModel;
use sentez_types::{names, InstanceId, Rect, UDim2, Variant, Vector2};
use std::sync::Arc;
mod canvas_group;
mod properties;
mod rect;
use properties::*;
use rect::*;
mod screen_gui;
pub use screen_gui::screen_frame;
use screen_gui::*;
pub use screen_gui::{corner_segments, screens};
mod gui_object;
use gui_object::*;
pub use gui_object::{hit, Placement};
mod scrolling_frame;
pub use scrolling_frame::{scroll, Scroll};
mod ui_padding;
pub use ui_padding::padded;
mod ui_corner;
use ui_corner::*;
mod publish;
pub use publish::publish;

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    pub id: InstanceId,
    pub rect: Rect,
    /// Where the element may paint and be hit: the screen cut by every clipping ancestor.
    pub clip: Rect,
    /// `UICorner` radii in pixels: top left, top right, bottom right, bottom left.
    pub radius: [f32; 4],
    /// Set on a `ScrollingFrame`.
    pub scroll: Option<Scroll>,
    /// Rounded outlines of the `CanvasGroup` ancestors, outermost first; each cuts its descendants.
    pub masks: Arc<[Mask]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mask {
    pub rect: Rect,
    pub radius: [f32; 4],
}

impl Mask {
    /// Whether `point` is inside the rounded outline.
    pub fn contains(&self, point: Vector2) -> bool {
        let r = self.rect;
        if !contains(r, point) {
            return false;
        }
        let corners = [
            (r.min.x, r.min.y, 1., 1.),
            (r.max.x, r.min.y, -1., 1.),
            (r.max.x, r.max.y, -1., -1.),
            (r.min.x, r.max.y, 1., -1.),
        ];
        corners
            .iter()
            .zip(self.radius)
            .all(|(&(x, y, dx, dy), radius)| {
                let (cx, cy) = (x + dx * radius, y + dy * radius);
                let (px, py) = ((cx - point.x) * dx, (cy - point.y) * dy);
                px <= 0. || py <= 0. || px * px + py * py <= radius * radius
            })
    }
}

struct Walk<'a> {
    preview: &'a [Placement],
    dm: &'a DataModel,
    /// `ZIndexBehavior.Sibling`: `ZIndex` only orders siblings and children stay above parents.
    sibling: bool,
    out: Vec<(i64, Element)>,
    /// Also lay out invisible objects, which still report their geometry.
    hidden: bool,
    masks: Arc<[Mask]>,
}

impl Walk<'_> {
    fn children(&mut self, parent: InstanceId, frame: Rect, clip: Rect) {
        let dm = self.dm;
        let mut children = Vec::new();
        collect(dm, parent, names::GuiObject, &mut children);
        let invisible: Vec<InstanceId> = children
            .iter()
            .copied()
            .filter(|&id| !flag(dm, id, names::Visible))
            .collect();
        children.retain(|&id| flag(dm, id, names::Visible));
        if self.sibling {
            children.sort_by_key(|&id| integer(dm, id, names::ZIndex));
        }
        let frame = padded(dm, parent, frame);
        let listed = arranged(dm, parent, frame, &children, self.preview);
        if self.hidden {
            children.extend(invisible);
        }
        for id in children {
            let rect = listed
                .iter()
                .find(|(listed, _)| *listed == id)
                .map_or_else(|| place(dm, id, frame, self.preview), |(_, rect)| *rect);
            let scroll = dm
                .is_a(id, names::ScrollingFrame)
                .then(|| self.scrolling(id, rect));
            let element = Element {
                id,
                rect,
                clip,
                radius: corners(dm, id, rect),
                scroll,
                masks: self.masks.clone(),
            };
            let group = dm
                .is_a(id, names::CanvasGroup)
                .then(|| canvas_group::mask(&element));
            self.out.push((integer(dm, id, names::ZIndex), element));
            let inner =
                if group.is_some() || scroll.is_some() || flag(dm, id, names::ClipsDescendants) {
                    intersect(clip, rect)
                } else {
                    clip
                };
            let content = scroll.map_or(rect, |s| {
                let min = Vector2::new(rect.min.x - s.position.x, rect.min.y - s.position.y);
                Rect::new(min, Vector2::new(min.x + s.canvas.x, min.y + s.canvas.y))
            });
            let outer = self.masks.clone();
            if let Some(mask) = group.flatten() {
                self.masks = outer.iter().copied().chain([mask]).collect();
            }
            self.children(id, content, inner);
            self.masks = outer;
        }
    }
}

/// Rectangles the parent's list or grid layout gives the visible children; empty without one.
fn arranged(
    dm: &DataModel,
    parent: InstanceId,
    frame: Rect,
    children: &[InstanceId],
    preview: &[Placement],
) -> Vec<(InstanceId, Rect)> {
    if let Some(layout) = dm.find_first_child_of_class(parent, names::UIListLayout) {
        layouts::list(dm, parent, layout, frame, children, preview)
    } else if let Some(layout) = dm.find_first_child_of_class(parent, names::UIGridLayout) {
        layouts::grid(dm, parent, layout, frame, children)
    } else {
        Vec::new()
    }
}

/// Visible elements of the enabled `screens` on a `size` screen, back to front.
pub fn layout(dm: &DataModel, screens: &[InstanceId], size: Vector2) -> Vec<Element> {
    layout_preview(dm, screens, size, None)
}

/// Resolve a transient placement and its descendants without mutating the model.
pub fn layout_preview(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    preview: Option<Placement>,
) -> Vec<Element> {
    layout_preview_many(dm, screens, size, preview.as_slice())
}

pub fn layout_preview_many(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    preview: &[Placement],
) -> Vec<Element> {
    walk_screens(dm, screens, size, preview, false)
}

fn walk_screens(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    preview: &[Placement],
    hidden: bool,
) -> Vec<Element> {
    let screen = Rect::new(Vector2::ZERO, size);
    let mut screens: Vec<InstanceId> = screens
        .iter()
        .copied()
        .filter(|&id| hidden || flag(dm, id, names::Enabled))
        .collect();
    screens.sort_by_key(|&id| integer(dm, id, names::DisplayOrder));
    let mut out = Vec::new();
    for gui in screens {
        let mut walk = Walk {
            preview,
            dm,
            sibling: !is_global(dm, gui),
            out: Vec::new(),
            hidden,
            masks: Arc::default(),
        };
        let frame = screen_frame(dm, gui, screen);
        walk.children(gui, frame, screen);
        if !walk.sibling {
            walk.out.sort_by_key(|(z, _)| *z);
        }
        out.extend(walk.out.into_iter().map(|(_, element)| element));
    }
    out
}

#[cfg(test)]
mod tests;

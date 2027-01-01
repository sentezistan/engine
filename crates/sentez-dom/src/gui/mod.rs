//! Screen GUI layout: one uncached pass from the DataModel to rectangles in paint order.
//! Painting and hit testing read the same list.

mod automatic_size;
use automatic_size::Sizing;
pub use automatic_size::TextMetrics;
mod ui_constraint;
use ui_constraint::constrain;
pub use ui_constraint::text_size_bounds;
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
pub use screen_gui::{
    canvas_work_limit, corner_segments, headless_size, screens, small_caps_scale, text_size_cap,
};
mod gui_object;
use gui_object::*;
pub use gui_object::{hit, size_basis, Placement};
mod scrolling_frame;
pub use scrolling_frame::{scroll, Scroll};
mod ui_padding;
pub use ui_padding::padded;
mod ui_corner;
use ui_corner::*;
mod publish;
pub use publish::{layout_and_publish, layout_with_metrics, publish};

#[derive(Clone, Debug, PartialEq)]
pub struct Element {
    /// Parent content area after padding and scrolling, in layout coordinates.
    pub parent_frame: Rect,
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
    /// Compositing groups, outermost first, including the element itself.
    pub groups: Option<Arc<[InstanceId]>>,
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
    /// During automatic canvas measurement only direct child bounds are needed.
    measured: Option<Vector2>,
    sizing: &'a Sizing<'a>,
    dm: &'a DataModel,
    /// `ZIndexBehavior.Sibling`: `ZIndex` only orders siblings and children stay above parents.
    sibling: bool,
    out: Vec<(i64, bool, Element)>,
    /// Also lay out invisible objects, which still report their geometry.
    hidden: bool,
    invisible: bool,
    masks: Arc<[Mask]>,
    groups: Option<Arc<[InstanceId]>>,
}

impl Walk<'_> {
    fn children(&mut self, parent: InstanceId, frame: Rect, clip: Rect) {
        let dm = self.dm;
        let mut children = Vec::new();
        collect(dm, parent, names::GuiObject, &mut children);
        let mut invisible = Vec::new();
        children.retain(|&id| {
            if flag(dm, id, names::Visible) {
                true
            } else {
                if self.hidden {
                    invisible.push(id);
                }
                false
            }
        });
        let frame = padded(dm, parent, frame);
        let listed: std::collections::HashMap<_, _> =
            arranged(dm, parent, frame, &children, self.sizing)
                .into_iter()
                .collect();
        // Layout ties use tree order. Paint order is independent of layout.
        if self.sibling && self.measured.is_none() {
            children.sort_by_key(|&id| integer(dm, id, names::ZIndex));
        }
        let visible_count = children.len();
        let ancestor_hidden = self.invisible;
        if self.hidden {
            children.extend(invisible);
        }
        for (index, id) in children.into_iter().enumerate() {
            self.invisible = ancestor_hidden || index >= visible_count;
            let rect = listed
                .get(&id)
                .copied()
                .unwrap_or_else(|| place(dm, id, frame, self.sizing));
            if let Some(max) = &mut self.measured {
                max.x = max.x.max(rect.max.x);
                max.y = max.y.max(rect.max.y);
                continue;
            }
            let scroll = dm
                .is_a(id, names::ScrollingFrame)
                .then(|| self.scrolling(id, rect, extent(frame)));
            let outer_groups = self.groups.clone();
            let is_group = dm.is_a(id, names::CanvasGroup);
            if is_group {
                let ancestors = outer_groups.as_deref().unwrap_or_default();
                self.groups = Some(ancestors.iter().copied().chain([id]).collect());
            }
            let element = Element {
                groups: self.groups.clone(),
                parent_frame: frame,
                id,
                rect,
                clip,
                radius: corners(dm, id, rect),
                scroll,
                masks: self.masks.clone(),
            };
            let group = is_group.then(|| canvas_group::mask(&element));
            self.out
                .push((integer(dm, id, names::ZIndex), self.invisible, element));
            let inner =
                if group.is_some() || scroll.is_some() || flag(dm, id, names::ClipsDescendants) {
                    intersect(clip, rect)
                } else {
                    clip
                };
            let content = scroll.map_or(rect, |s| {
                let min = Vector2::new(
                    rect.min.x + s.left_gutter - s.position.x,
                    rect.min.y - s.position.y,
                );
                Rect::new(min, Vector2::new(min.x + s.basis.x, min.y + s.basis.y))
            });
            let outer = self.masks.clone();
            if let Some(mask) = group.flatten() {
                self.masks = outer.iter().copied().chain([mask]).collect();
            }
            self.children(id, content, inner);
            self.groups = outer_groups;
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
    sizing: &Sizing<'_>,
) -> Vec<(InstanceId, Rect)> {
    if let Some(layout) = dm.find_first_child_of_class(parent, names::UIListLayout) {
        layouts::list(dm, layout, frame, children, sizing)
    } else if let Some(layout) = dm.find_first_child_of_class(parent, names::UIGridLayout) {
        layouts::grid(dm, layout, frame, children)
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
    walk_screens(
        dm,
        screens,
        size,
        &Sizing {
            preview,
            ..Default::default()
        },
        None,
    )
}

/// Resolve a paint-only layout or drag preview with host font metrics.
pub fn layout_measured(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    preview: &[Placement],
    text: &dyn TextMetrics,
) -> Vec<Element> {
    walk_screens(
        dm,
        screens,
        size,
        &Sizing {
            preview,
            text: Some(text),
            ..Default::default()
        },
        None,
    )
}

#[derive(Default)]
struct Geometry {
    rects: Vec<(InstanceId, InstanceId, Rect)>,
    scrolls: Vec<(InstanceId, Vector2, Vector2)>,
}

fn walk_screens(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    sizing: &Sizing<'_>,
    mut geometry: Option<&mut Geometry>,
) -> Vec<Element> {
    let hidden = geometry.is_some();
    let screen = Rect::new(Vector2::ZERO, size);
    let mut screens: Vec<InstanceId> = screens
        .iter()
        .copied()
        .filter(|&id| hidden || flag(dm, id, names::Enabled))
        .collect();
    screens.sort_by_key(|&id| (integer(dm, id, names::DisplayOrder), dm.screen_order(id)));
    let mut out = Vec::new();
    for gui in screens {
        let mut walk = Walk {
            measured: None,
            sizing,
            dm,
            sibling: !is_global(dm, gui),
            out: Vec::new(),
            hidden,
            invisible: hidden && !flag(dm, gui, names::Enabled),
            masks: Arc::default(),
            groups: None,
        };
        let frame = screen_frame(dm, gui, screen);
        walk.children(gui, frame, screen);
        if !walk.sibling {
            walk.out.sort_by_key(|(z, _, _)| *z);
        }
        for (_, invisible, element) in walk.out {
            if let Some(all) = geometry.as_mut() {
                all.rects.push((gui, element.id, element.rect));
                if let Some(scroll) = element.scroll {
                    all.scrolls.push((element.id, scroll.canvas, scroll.window));
                }
            }
            if !invisible {
                out.push(element);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests;

//! Screen GUI layout: one uncached pass from the DataModel to rectangles in paint order.
//! Painting and hit testing read the same list.

#[path = "gui_drag.rs"]
mod drag;
#[path = "gui_layouts.rs"]
mod layouts;
pub use drag::{drag_start, Drag};

use crate::DataModel;
use sentez_types::{names, InstanceId, Rect, UDim2, Variant, Vector2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Element {
    pub id: InstanceId,
    pub rect: Rect,
    /// Where the element may paint and be hit: the screen cut by every clipping ancestor.
    pub clip: Rect,
    /// `UICorner` radii in pixels: top left, top right, bottom right, bottom left.
    pub radius: [f32; 4],
    /// Set on a `ScrollingFrame`.
    pub scroll: Option<Scroll>,
    /// Rounded outline of the nearest `CanvasGroup` ancestor, which cuts its descendants.
    pub mask: Option<Mask>,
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

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Scroll {
    pub canvas: Vector2,
    /// `CanvasPosition` held inside the canvas; the property itself is left as written.
    pub position: Vector2,
}

/// The `ScreenGui`s on screen: the local player's copies while playing, `StarterGui` otherwise.
pub fn screens(dm: &DataModel, playing: bool) -> Vec<InstanceId> {
    let container = if playing {
        dm.find_service(names::Players)
            .and_then(|players| match dm.property(players, names::LocalPlayer) {
                Some(Variant::Ref(player)) => player,
                _ => None,
            })
            .and_then(|player| dm.find_first_child_of_class(player, names::PlayerGui))
    } else {
        dm.find_service(names::StarterGui)
    };
    let mut found = Vec::new();
    if let Some(container) = container {
        collect(dm, container, names::ScreenGui, &mut found);
    }
    found
}

/// Nearest descendants of `parent` that are a `class`, looking through folders and the like.
fn collect(dm: &DataModel, parent: InstanceId, class: &str, out: &mut Vec<InstanceId>) {
    for &child in dm.children(parent) {
        if dm.is_a(child, class) {
            out.push(child);
        } else if !dm.is_a(child, names::LayerCollector) {
            collect(dm, child, class, out);
        }
    }
}

fn integer(dm: &DataModel, id: InstanceId, name: &str) -> i64 {
    dm.property(id, name)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as i64
}

fn flag(dm: &DataModel, id: InstanceId, name: &str) -> bool {
    dm.property(id, name)
        .and_then(|v| v.as_bool())
        .unwrap_or_default()
}

fn udim2(dm: &DataModel, id: InstanceId, name: &str) -> UDim2 {
    match dm.property(id, name) {
        Some(Variant::UDim2(v)) => v,
        _ => UDim2::default(),
    }
}

/// Position and size are relative to the parent; `AnchorPoint` picks the point of the element
/// that lands on the position.
fn place(dm: &DataModel, id: InstanceId, parent: Rect, preview: Option<Placement>) -> Rect {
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

fn intersect(a: Rect, b: Rect) -> Rect {
    let min = Vector2::new(a.min.x.max(b.min.x), a.min.y.max(b.min.y));
    let max = Vector2::new(a.max.x.min(b.max.x), a.max.y.min(b.max.y));
    Rect::new(min, Vector2::new(max.x.max(min.x), max.y.max(min.y)))
}

#[derive(Clone, Copy)]
pub struct Placement {
    pub id: InstanceId,
    pub position: UDim2,
    pub size: UDim2,
}

struct Walk<'a> {
    preview: Option<Placement>,
    dm: &'a DataModel,
    /// `ZIndexBehavior.Sibling`: `ZIndex` only orders siblings and children stay above parents.
    sibling: bool,
    out: Vec<(i64, Element)>,
    /// Also lay out invisible objects, which still report their geometry.
    hidden: bool,
    mask: Option<Mask>,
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
                mask: self.mask,
            };
            self.out.push((integer(dm, id, names::ZIndex), element));
            let group = dm.is_a(id, names::CanvasGroup);
            let inner = if group || scroll.is_some() || flag(dm, id, names::ClipsDescendants) {
                intersect(clip, rect)
            } else {
                clip
            };
            let content = scroll.map_or(rect, |s| {
                let min = Vector2::new(rect.min.x - s.position.x, rect.min.y - s.position.y);
                Rect::new(min, Vector2::new(min.x + s.canvas.x, min.y + s.canvas.y))
            });
            let outer = self.mask;
            if group && element.radius != [0.; 4] {
                self.mask = Some(Mask {
                    rect,
                    radius: element.radius,
                });
            }
            self.children(id, content, inner);
            self.mask = outer;
        }
    }

    fn scrolling(&self, id: InstanceId, window: Rect) -> Scroll {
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
                mask: None,
            };
            let inner = Rect::new(
                window.min,
                Vector2::new(window.min.x + canvas.x, window.min.y + canvas.y),
            );
            dry.children(id, inner, inner);
            for (_, e) in &dry.out {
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

fn extent(r: Rect) -> Vector2 {
    Vector2::new(r.max.x - r.min.x, r.max.y - r.min.y)
}

fn enum_name<'a>(
    dm: &'a DataModel,
    id: InstanceId,
    property: &str,
    enumeration: &str,
) -> Option<&'a str> {
    let value = dm.property(id, property)?.as_enum_value()?;
    let item = dm.db().enum_info(enumeration)?.by_value(value)?;
    Some(item.name.as_str())
}

fn udim(dm: &DataModel, id: InstanceId, name: &str, space: f32) -> f32 {
    match dm.property(id, name) {
        Some(Variant::UDim(v)) => v.scale * space + v.offset as f32,
        _ => 0.,
    }
}

/// The frame children are laid out in once the parent's `UIPadding` is taken off.
fn padded(dm: &DataModel, parent: InstanceId, frame: Rect) -> Rect {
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

/// Rectangles the parent's list or grid layout gives the visible children; empty without one.
fn arranged(
    dm: &DataModel,
    parent: InstanceId,
    frame: Rect,
    children: &[InstanceId],
    preview: Option<Placement>,
) -> Vec<(InstanceId, Rect)> {
    if let Some(layout) = dm.find_first_child_of_class(parent, names::UIListLayout) {
        layouts::list(dm, parent, layout, frame, children, preview)
    } else if let Some(layout) = dm.find_first_child_of_class(parent, names::UIGridLayout) {
        layouts::grid(dm, parent, layout, frame, children)
    } else {
        Vec::new()
    }
}

fn corners(dm: &DataModel, id: InstanceId, rect: Rect) -> [f32; 4] {
    let Some(corner) = dm.find_first_child_of_class(id, names::UICorner) else {
        return [0.; 4];
    };
    let size = extent(rect);
    let short = size.x.min(size.y);
    let written = |name: &str| {
        dm.instance(corner)
            .is_some_and(|i| i.props.contains_key(name))
    };
    [
        names::TopLeftRadius,
        names::TopRightRadius,
        names::BottomRightRadius,
        names::BottomLeftRadius,
    ]
    .map(|name| {
        // Files from before per-corner radii carry only `CornerRadius`.
        let from = if !written(name) && written(names::CornerRadius) {
            names::CornerRadius
        } else {
            name
        };
        udim(dm, corner, from, short).min(short / 2.).max(0.)
    })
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

/// Writes `AbsolutePosition`, `AbsoluteSize` and `AbsoluteContentSize` from a finished layout.
/// Only changed values are written, so property signals fire on real changes.
pub fn publish(dm: &mut DataModel, screens: &[InstanceId], elements: &[Element], size: Vector2) {
    let viewport = Rect::new(Vector2::ZERO, size);
    // Invisible objects report geometry too, so they need their own pass.
    let all = walk_screens(dm, screens, size, None, true);
    let elements = if all.len() > elements.len() {
        &all
    } else {
        elements
    };
    let mut writes = Vec::new();
    for &gui in screens {
        let frame = screen_frame(dm, gui, viewport);
        // Positions are reported from below the top bar once a screen states how it treats it.
        let origin = match dm
            .instance(gui)
            .and_then(|i| i.props.get(names::IgnoreGuiInset))
        {
            Some(_) => settings().gui.top_inset,
            None => 0.,
        };
        let mut owned = vec![(gui, frame)];
        owned.extend(
            elements
                .iter()
                .filter(|e| dm.is_descendant_of(e.id, gui))
                .map(|e| (e.id, e.rect)),
        );
        for &(id, rect) in &owned {
            let at = Vector2::new(rect.min.x, rect.min.y - origin);
            writes.push((id, names::AbsolutePosition, at));
            writes.push((id, names::AbsoluteSize, extent(rect)));
            let layout = dm
                .find_first_child_of_class(id, names::UIListLayout)
                .or_else(|| dm.find_first_child_of_class(id, names::UIGridLayout));
            if let Some(layout) = layout {
                let bounds = owned
                    .iter()
                    .filter(|(child, _)| {
                        dm.parent(*child) == Some(id) && flag(dm, *child, names::Visible)
                    })
                    .map(|(_, r)| *r)
                    .reduce(|a, b| {
                        Rect::new(
                            Vector2::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
                            Vector2::new(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
                        )
                    });
                writes.push((
                    layout,
                    names::AbsoluteContentSize,
                    bounds.map_or(Vector2::ZERO, extent),
                ));
                if dm.is_a(layout, names::UIGridLayout) {
                    let count = dm
                        .children(id)
                        .iter()
                        .filter(|&&c| dm.is_a(c, names::GuiObject) && flag(dm, c, names::Visible))
                        .count();
                    let frame = padded(dm, id, rect);
                    let (cell, columns, rows) = layouts::grid_shape(dm, layout, frame, count);
                    writes.push((layout, names::AbsoluteCellSize, cell));
                    let shape = Vector2::new(columns as f32, rows as f32);
                    writes.push((layout, names::AbsoluteCellCount, shape));
                }
            }
        }
    }
    for (id, name, value) in writes {
        let value = Variant::Vector2(value);
        if dm.property(id, name).as_ref() != Some(&value) {
            // Every target is a GuiBase2d or layout, which declare these members.
            let _ = dm.set_runtime_property(id, name, value);
        }
    }
}

fn is_global(dm: &DataModel, gui: InstanceId) -> bool {
    dm.property(gui, names::ZIndexBehavior)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info("ZIndexBehavior")?.by_value(v))
        .is_some_and(|item| item.name == "Global")
}

#[derive(serde::Deserialize)]
struct Player {
    gui: Gui,
}
#[derive(serde::Deserialize)]
struct Gui {
    top_inset: f32,
    corner_segments: u16,
    drag_scroll: f32,
    layout_slack: f32,
}

fn settings() -> &'static Player {
    static SETTINGS: std::sync::LazyLock<Player> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!("../../../data/config/player.toml")).expect("gui")
    });
    &SETTINGS
}

/// Straight segments used to draw one rounded corner.
pub fn corner_segments() -> u16 {
    settings().gui.corner_segments
}

fn screen_frame(dm: &DataModel, gui: InstanceId, mut screen: Rect) -> Rect {
    // Older places omit this property and use the entire viewport.
    if matches!(
        dm.instance(gui)
            .and_then(|i| i.props.get(names::IgnoreGuiInset)),
        Some(Variant::Bool(false))
    ) {
        screen.min.y = settings().gui.top_inset.min(screen.max.y).max(0.);
    }
    screen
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
    walk_screens(dm, screens, size, preview, false)
}

fn walk_screens(
    dm: &DataModel,
    screens: &[InstanceId],
    size: Vector2,
    preview: Option<Placement>,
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
            mask: None,
        };
        let frame = screen_frame(dm, gui, screen);
        walk.children(gui, frame, frame);
        if !walk.sibling {
            walk.out.sort_by_key(|(z, _)| *z);
        }
        out.extend(walk.out.into_iter().map(|(_, element)| element));
    }
    out
}

fn contains(r: Rect, point: Vector2) -> bool {
    point.x >= r.min.x && point.x < r.max.x && point.y >= r.min.y && point.y < r.max.y
}

/// The topmost element under `point`, honouring clipping.
pub fn hit(elements: &[Element], point: Vector2) -> Option<InstanceId> {
    elements
        .iter()
        .rev()
        .find(|e| {
            contains(e.rect, point)
                && contains(e.clip, point)
                && e.mask.is_none_or(|m| m.contains(point))
        })
        .map(|e| e.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> DataModel {
        DataModel::new(sentez_reflection::embedded())
    }

    fn add(dm: &mut DataModel, class: &str, parent: InstanceId) -> InstanceId {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        id
    }

    fn set(dm: &mut DataModel, id: InstanceId, name: &str, value: Variant) {
        dm.set_property(id, name, value).unwrap();
    }

    fn frame(dm: &mut DataModel, parent: InstanceId, pos: UDim2, size: UDim2) -> InstanceId {
        let id = add(dm, names::Frame, parent);
        set(dm, id, names::Position, Variant::UDim2(pos));
        set(dm, id, names::Size, Variant::UDim2(size));
        id
    }

    fn gui(dm: &mut DataModel) -> InstanceId {
        let starter = dm.get_service(names::StarterGui).unwrap();
        add(dm, names::ScreenGui, starter)
    }

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Rect {
        Rect::new(Vector2::new(x0, y0), Vector2::new(x1, y1))
    }

    fn shown(dm: &DataModel, w: f32, h: f32) -> Vec<Element> {
        layout(dm, &screens(dm, false), Vector2::new(w, h))
    }

    fn ids(elements: &[Element]) -> Vec<InstanceId> {
        elements.iter().map(|e| e.id).collect()
    }

    #[test]
    fn explicit_inset_affects_scale_clip_and_hit_together() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let id = frame(&mut dm, gui, UDim2::default(), UDim2::new(1., 0, 0.5, 0));
        set(&mut dm, gui, names::IgnoreGuiInset, Variant::Bool(false));
        let items = shown(&dm, 800., 600.);
        assert_eq!(items[0].rect, rect(0., 58., 800., 329.));
        assert_eq!(hit(&items, Vector2::new(1., 55.)), None);
        assert_eq!(hit(&items, Vector2::new(1., 58.)), Some(id));
        set(&mut dm, gui, names::IgnoreGuiInset, Variant::Bool(true));
        assert_eq!(shown(&dm, 800., 600.)[0].rect, rect(0., 0., 800., 300.));
    }

    #[test]
    fn rectangles_follow_parent_size_and_anchor_on_two_screens() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let panel = frame(
            &mut dm,
            gui,
            UDim2::new(0.5, 0, 0.5, 0),
            UDim2::new(0.5, 20, 0.25, 0),
        );
        set(
            &mut dm,
            panel,
            names::AnchorPoint,
            Variant::Vector2(Vector2::new(0.5, 0.5)),
        );
        let badge = frame(
            &mut dm,
            panel,
            UDim2::new(1.0, -10, 0.0, 5),
            UDim2::new(0.1, 0, 0.5, 0),
        );
        set(
            &mut dm,
            badge,
            names::AnchorPoint,
            Variant::Vector2(Vector2::new(1.0, 0.0)),
        );
        let small = shown(&dm, 800.0, 600.0);
        assert_eq!(ids(&small), [panel, badge]);
        assert_eq!(small[0].rect, rect(190.0, 225.0, 610.0, 375.0));
        assert_eq!(small[1].rect, rect(558.0, 230.0, 600.0, 305.0));
        let large = shown(&dm, 1280.0, 720.0);
        assert_eq!(large[0].rect, rect(310.0, 270.0, 970.0, 450.0));
        assert_eq!(large[1].rect, rect(894.0, 275.0, 960.0, 365.0));
    }

    #[test]
    fn folders_are_transparent_and_hidden_branches_disappear() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let folder = add(&mut dm, "Folder", gui);
        let outer = frame(
            &mut dm,
            folder,
            UDim2::default(),
            UDim2::new(0.5, 0, 0.5, 0),
        );
        let inner = frame(&mut dm, outer, UDim2::default(), UDim2::new(1.0, 0, 1.0, 0));
        assert_eq!(ids(&shown(&dm, 100.0, 100.0)), [outer, inner]);
        set(&mut dm, outer, names::Visible, Variant::Bool(false));
        assert!(shown(&dm, 100.0, 100.0).is_empty());
        set(&mut dm, outer, names::Visible, Variant::Bool(true));
        set(&mut dm, gui, names::Enabled, Variant::Bool(false));
        assert!(shown(&dm, 100.0, 100.0).is_empty());
    }

    #[test]
    fn nested_clipping_limits_paint_and_hits() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let outer = frame(
            &mut dm,
            gui,
            UDim2::default(),
            UDim2::new(0.0, 100, 0.0, 100),
        );
        set(&mut dm, outer, names::ClipsDescendants, Variant::Bool(true));
        let inner = frame(
            &mut dm,
            outer,
            UDim2::new(0.0, 50, 0.0, 50),
            UDim2::new(0.0, 100, 0.0, 30),
        );
        set(&mut dm, inner, names::ClipsDescendants, Variant::Bool(true));
        let leaf = frame(&mut dm, inner, UDim2::default(), UDim2::new(2.0, 0, 3.0, 0));
        let shown = shown(&dm, 800.0, 600.0);
        assert_eq!(shown[1].clip, rect(0.0, 0.0, 100.0, 100.0));
        assert_eq!(shown[2].clip, rect(50.0, 50.0, 100.0, 80.0));
        assert_eq!(hit(&shown, Vector2::new(60.0, 60.0)), Some(leaf));
        assert_eq!(hit(&shown, Vector2::new(120.0, 60.0)), None);
        assert_eq!(hit(&shown, Vector2::new(60.0, 90.0)), Some(outer));
    }

    #[test]
    fn zindex_orders_siblings_by_default_and_everything_when_global() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let size = UDim2::new(0.0, 10, 0.0, 10);
        let back = frame(&mut dm, gui, UDim2::default(), size);
        let child = frame(&mut dm, back, UDim2::default(), size);
        let front = frame(&mut dm, gui, UDim2::default(), size);
        set(&mut dm, back, names::ZIndex, Variant::Int(2));
        assert_eq!(ids(&shown(&dm, 50.0, 50.0)), [front, back, child]);
        let behavior = dm.db().enum_info("ZIndexBehavior").unwrap();
        let global = behavior.by_name("Global").unwrap().value;
        set(
            &mut dm,
            gui,
            names::ZIndexBehavior,
            Variant::Enum(sentez_types::EnumValue::new("ZIndexBehavior", global)),
        );
        assert_eq!(ids(&shown(&dm, 50.0, 50.0)), [child, front, back]);
    }

    #[test]
    fn display_order_stacks_screens() {
        let mut dm = model();
        let top = gui(&mut dm);
        let bottom = gui(&mut dm);
        set(&mut dm, top, names::DisplayOrder, Variant::Int(5));
        let size = UDim2::new(0.0, 10, 0.0, 10);
        let above = frame(&mut dm, top, UDim2::default(), size);
        let below = frame(&mut dm, bottom, UDim2::default(), size);
        assert_eq!(ids(&shown(&dm, 50.0, 50.0)), [below, above]);
    }

    fn put(dm: &mut DataModel, id: InstanceId, name: &str, x: f32, y: f32) {
        set(dm, id, name, Variant::Vector2(Vector2::new(x, y)));
    }

    fn property(dm: &DataModel, id: InstanceId, name: &str) -> Vector2 {
        match dm.property(id, name) {
            Some(Variant::Vector2(v)) => v,
            other => panic!("{name}: {other:?}"),
        }
    }

    #[test]
    fn list_layout_corners_and_published_absolutes() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let size = |w, h| UDim2::new(0., w, 0., h);
        let panel = frame(&mut dm, gui, size(10, 20), size(200, 100));
        let second = frame(&mut dm, panel, size(77, 77), size(50, 30));
        let first = frame(&mut dm, panel, size(0, 0), size(60, 20));
        set(&mut dm, first, names::LayoutOrder, Variant::Int(1));
        set(&mut dm, second, names::LayoutOrder, Variant::Int(2));
        let layout_id = add(&mut dm, names::UIListLayout, panel);
        let order = dm.db().enum_info("SortOrder").unwrap();
        let order = order
            .items
            .iter()
            .find(|i| i.name == "LayoutOrder")
            .unwrap()
            .value;
        set(
            &mut dm,
            layout_id,
            names::SortOrder,
            Variant::Enum(sentez_types::EnumValue::new("SortOrder", order)),
        );
        set(
            &mut dm,
            layout_id,
            names::Padding,
            Variant::UDim(sentez_types::UDim {
                scale: 0.,
                offset: 5,
            }),
        );
        let corner = add(&mut dm, names::UICorner, panel);
        assert_eq!(shown(&dm, 800., 600.)[0].radius, [8.; 4]);
        let wide = sentez_types::UDim {
            scale: 0.,
            offset: 12,
        };
        set(&mut dm, corner, names::CornerRadius, Variant::UDim(wide));
        let items = shown(&dm, 800., 600.);
        assert_eq!(items[0].radius, [12.; 4]);
        let of = |id| items.iter().find(|e| e.id == id).unwrap().rect;
        assert_eq!(of(first), rect(10., 20., 70., 40.));
        assert_eq!(of(second), rect(10., 45., 60., 75.));
        let roots = screens(&dm, false);
        publish(&mut dm, &roots, &items, Vector2::new(800., 600.));
        assert_eq!(
            property(&dm, second, names::AbsolutePosition),
            Vector2::new(10., 45.)
        );
        assert_eq!(
            property(&dm, panel, names::AbsoluteSize),
            Vector2::new(200., 100.)
        );
        assert_eq!(
            property(&dm, layout_id, names::AbsoluteContentSize),
            Vector2::new(60., 55.)
        );
    }

    #[test]
    fn scrolling_frame_moves_and_clips_its_canvas() {
        let mut dm = model();
        let gui = gui(&mut dm);
        let size = |w, h| UDim2::new(0., w, 0., h);
        let window = add(&mut dm, names::ScrollingFrame, gui);
        set(&mut dm, window, names::Size, Variant::UDim2(size(100, 100)));
        set(
            &mut dm,
            window,
            names::CanvasSize,
            Variant::UDim2(size(0, 300)),
        );
        let low = frame(&mut dm, window, size(0, 150), size(100, 50));
        let items = shown(&dm, 800., 600.);
        assert_eq!(hit(&items, Vector2::new(5., 155.)), None);
        let at = Vector2::new(5., 5.);
        assert!(scroll(&mut dm, &items, at, Vector2::new(0., 120.)));
        let items = shown(&dm, 800., 600.);
        assert_eq!(hit(&items, Vector2::new(5., 35.)), Some(low));
        assert!(scroll(&mut dm, &items, at, Vector2::new(0., 999.)));
        assert_eq!(
            property(&dm, window, names::CanvasPosition),
            Vector2::new(0., 200.)
        );
        // A script's out-of-range value is shown clamped and never rewritten.
        put(&mut dm, window, names::CanvasPosition, 0., 5000.);
        let items = shown(&dm, 800., 600.);
        assert_eq!(items[0].scroll.unwrap().position, Vector2::new(0., 200.));
        assert_eq!(
            property(&dm, window, names::CanvasPosition),
            Vector2::new(0., 5000.)
        );
    }
}

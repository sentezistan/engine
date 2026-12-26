//! Screen GUI layout: one uncached pass from the DataModel to rectangles in paint order.
//! Painting and hit testing read the same list.

use crate::DataModel;
use sentez_types::{names, InstanceId, Rect, UDim2, Variant, Vector2};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Element {
    pub id: InstanceId,
    pub rect: Rect,
    /// Where the element may paint and be hit: the screen cut by every clipping ancestor.
    pub clip: Rect,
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
}

impl Walk<'_> {
    fn children(&mut self, parent: InstanceId, frame: Rect, clip: Rect) {
        let dm = self.dm;
        let mut children = Vec::new();
        collect(dm, parent, names::GuiObject, &mut children);
        if self.sibling {
            children.sort_by_key(|&id| integer(dm, id, names::ZIndex));
        }
        for id in children {
            if !flag(dm, id, names::Visible) {
                continue;
            }
            let rect = place(dm, id, frame, self.preview);
            self.out
                .push((integer(dm, id, names::ZIndex), Element { id, rect, clip }));
            let inner = if flag(dm, id, names::ClipsDescendants) {
                intersect(clip, rect)
            } else {
                clip
            };
            self.children(id, rect, inner);
        }
    }
}

fn is_global(dm: &DataModel, gui: InstanceId) -> bool {
    dm.property(gui, names::ZIndexBehavior)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info("ZIndexBehavior")?.by_value(v))
        .is_some_and(|item| item.name == "Global")
}

fn screen_frame(dm: &DataModel, gui: InstanceId, mut screen: Rect) -> Rect {
    #[derive(serde::Deserialize)]
    struct Player {
        gui: Gui,
    }
    #[derive(serde::Deserialize)]
    struct Gui {
        top_inset: f32,
    }
    static SETTINGS: std::sync::LazyLock<Player> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!("../../../data/config/player.toml")).expect("gui")
    });
    // Older places omit this property and use the entire viewport.
    if matches!(
        dm.instance(gui)
            .and_then(|i| i.props.get(names::IgnoreGuiInset)),
        Some(Variant::Bool(false))
    ) {
        screen.min.y = SETTINGS.gui.top_inset.min(screen.max.y).max(0.);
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
    let screen = Rect::new(Vector2::ZERO, size);
    let mut screens: Vec<InstanceId> = screens
        .iter()
        .copied()
        .filter(|&id| flag(dm, id, names::Enabled))
        .collect();
    screens.sort_by_key(|&id| integer(dm, id, names::DisplayOrder));
    let mut out = Vec::new();
    for gui in screens {
        let mut walk = Walk {
            preview,
            dm,
            sibling: !is_global(dm, gui),
            out: Vec::new(),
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

/// The topmost element under `point`, honouring clipping.
pub fn hit(elements: &[Element], point: Vector2) -> Option<InstanceId> {
    let inside = |r: Rect| {
        point.x >= r.min.x && point.x < r.max.x && point.y >= r.min.y && point.y < r.max.y
    };
    elements
        .iter()
        .rev()
        .find(|e| inside(e.rect) && inside(e.clip))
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
}

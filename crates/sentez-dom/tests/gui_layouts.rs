//! Wrapping and flex lists, grids, group masks, hidden geometry and drag scrolling.

use sentez_dom::gui::{self, drag_start, layout, screens};
use sentez_dom::DataModel;
use sentez_types::{InstanceId, Rect, UDim, UDim2, Variant, Vector2};

fn add(dm: &mut DataModel, class: &str, parent: InstanceId) -> InstanceId {
    let id = dm.create(class).unwrap();
    dm.set_parent(id, Some(parent)).unwrap();
    id
}

fn set(dm: &mut DataModel, id: InstanceId, name: &str, value: Variant) {
    dm.set_property(id, name, value).unwrap();
}

fn item(dm: &mut DataModel, id: InstanceId, property: &str, enumeration: &str, item: &str) {
    let info = dm.db().enum_info(enumeration).unwrap();
    let value = info.items.iter().find(|i| i.name == item).unwrap().value;
    set(
        dm,
        id,
        property,
        Variant::Enum(sentez_types::EnumValue::new(enumeration, value)),
    );
}

fn size(x: i32, y: i32) -> Variant {
    Variant::UDim2(UDim2::new(0., x, 0., y))
}

fn scene(class: &str, w: i32, h: i32, count: usize) -> (DataModel, InstanceId, Vec<InstanceId>) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service("StarterGui").unwrap();
    let screen = add(&mut dm, "ScreenGui", starter);
    let parent = add(&mut dm, class, screen);
    set(&mut dm, parent, "Size", size(w, h));
    let children = (0..count)
        .map(|i| {
            let child = add(&mut dm, "Frame", parent);
            set(&mut dm, child, "Name", Variant::String(format!("c{i}")));
            set(&mut dm, child, "Size", size(40, 20));
            child
        })
        .collect();
    (dm, parent, children)
}

fn rects(dm: &DataModel, ids: &[InstanceId]) -> Vec<Rect> {
    let elements = layout(dm, &screens(dm, false), Vector2::new(800., 600.));
    ids.iter()
        .map(|id| elements.iter().find(|e| e.id == *id).unwrap().rect)
        .collect()
}

fn corner(r: Rect) -> (f32, f32, f32, f32) {
    (r.min.x, r.min.y, r.max.x - r.min.x, r.max.y - r.min.y)
}

#[test]
fn flex_redistributes_space_after_a_sibling_hits_its_limit() {
    let (mut dm, parent, c) = scene("Frame", 200, 100, 2);
    let list = add(&mut dm, "UIListLayout", parent);
    item(
        &mut dm,
        list,
        "FillDirection",
        "FillDirection",
        "Horizontal",
    );
    item(&mut dm, list, "HorizontalFlex", "UIFlexAlignment", "Fill");
    let cap = add(&mut dm, "UISizeConstraint", c[0]);
    set(
        &mut dm,
        cap,
        "MaxSize",
        Variant::Vector2(Vector2::new(60., 100.)),
    );
    set(
        &mut dm,
        cap,
        "MinSize",
        Variant::Vector2(Vector2::new(35., 0.)),
    );
    for (width, first) in [(200, 60.), (60, 35.), (120, 60.)] {
        set(&mut dm, parent, "Size", size(width, 100));
        let r = rects(&dm, &c);
        assert_eq!(r[0].max.x, first);
        assert_eq!(r[1].min.x, first);
        assert_eq!(r[1].max.x, width as f32);
    }
}

#[test]
fn a_wrapping_row_starts_new_lines_and_flex_fills_them() {
    let (mut dm, parent, c) = scene("Frame", 100, 100, 3);
    let list = add(&mut dm, "UIListLayout", parent);
    item(
        &mut dm,
        list,
        "FillDirection",
        "FillDirection",
        "Horizontal",
    );
    item(&mut dm, list, "SortOrder", "SortOrder", "Name");
    set(&mut dm, list, "Wraps", Variant::Bool(true));
    let r = rects(&dm, &c);
    assert_eq!(corner(r[1]), (40., 0., 40., 20.));
    assert_eq!(corner(r[2]), (0., 20., 40., 20.));
    item(&mut dm, list, "HorizontalFlex", "UIFlexAlignment", "Fill");
    let r = rects(&dm, &c);
    assert_eq!(corner(r[1]), (50., 0., 50., 20.));
    assert_eq!(corner(r[2]), (0., 20., 100., 20.));
    item(
        &mut dm,
        list,
        "HorizontalFlex",
        "UIFlexAlignment",
        "SpaceBetween",
    );
    assert_eq!(corner(rects(&dm, &c)[1]), (60., 0., 40., 20.));
}

#[test]
fn a_flex_item_grows_shrinks_and_stretches_on_its_own_line() {
    let (mut dm, parent, c) = scene("Frame", 100, 60, 2);
    let list = add(&mut dm, "UIListLayout", parent);
    item(
        &mut dm,
        list,
        "FillDirection",
        "FillDirection",
        "Horizontal",
    );
    item(&mut dm, list, "SortOrder", "SortOrder", "Name");
    let flex = add(&mut dm, "UIFlexItem", c[1]);
    item(&mut dm, flex, "FlexMode", "UIFlexMode", "Fill");
    item(
        &mut dm,
        flex,
        "ItemLineAlignment",
        "ItemLineAlignment",
        "Stretch",
    );
    let r = rects(&dm, &c);
    assert_eq!(corner(r[0]), (0., 0., 40., 20.));
    assert_eq!(corner(r[1]), (40., 0., 60., 60.));
    set(&mut dm, c[1], "Size", size(90, 20));
    assert_eq!(corner(rects(&dm, &c)[1]), (40., 0., 60., 60.));
}

#[test]
fn a_grid_honours_cells_padding_limit_corner_and_reports_its_shape() {
    let (mut dm, parent, c) = scene("Frame", 100, 100, 5);
    let grid = add(&mut dm, "UIGridLayout", parent);
    item(&mut dm, grid, "SortOrder", "SortOrder", "Name");
    set(&mut dm, grid, "CellSize", size(30, 20));
    set(&mut dm, grid, "CellPadding", size(5, 2));
    let r = rects(&dm, &c);
    assert_eq!(corner(r[2]), (70., 0., 30., 20.));
    assert_eq!(corner(r[3]), (0., 22., 30., 20.));
    set(&mut dm, grid, "FillDirectionMaxCells", Variant::Int(2));
    assert_eq!(corner(rects(&dm, &c)[2]), (0., 22., 30., 20.));
    item(&mut dm, grid, "StartCorner", "StartCorner", "BottomRight");
    assert_eq!(corner(rects(&dm, &c)[0]), (35., 44., 30., 20.));
    let found = screens(&dm, false);
    let view = Vector2::new(800., 600.);
    let elements = layout(&dm, &found, view);
    gui::publish(&mut dm, &found, &elements, view);
    let read = |name| dm.property(grid, name);
    assert_eq!(
        read("AbsoluteCellCount"),
        Some(Variant::Vector2(Vector2::new(2., 3.)))
    );
    assert_eq!(
        read("AbsoluteContentSize"),
        Some(Variant::Vector2(Vector2::new(65., 64.)))
    );
}

#[test]
fn combined_layout_preserves_visibility_order_and_disabled_roots() {
    let (mut dm, parent, children) = scene("Frame", 300, 100, 4);
    let roots = screens(&dm, false);
    let view = Vector2::new(800., 600.);
    set(&mut dm, children[1], "Visible", Variant::Bool(false));
    for (id, key) in [(parent, "Visible"), (roots[0], "Enabled")] {
        for enabled in [false, true] {
            set(&mut dm, id, key, Variant::Bool(enabled));
            let expected = layout(&dm, &roots, view);
            assert_eq!(gui::layout_and_publish(&mut dm, &roots, view), expected);
        }
    }
}
#[test]
fn invisible_objects_and_their_children_still_report_geometry() {
    let (mut dm, parent, c) = scene("Frame", 100, 100, 1);
    set(&mut dm, c[0], "Position", size(10, 5));
    set(&mut dm, parent, "Visible", Variant::Bool(false));
    let found = screens(&dm, false);
    let view = Vector2::new(800., 600.);
    let elements = layout(&dm, &found, view);
    assert!(elements.is_empty());
    gui::publish(&mut dm, &found, &elements, view);
    assert_eq!(
        dm.property(c[0], "AbsolutePosition"),
        Some(Variant::Vector2(Vector2::new(10., 5.)))
    );
    assert_eq!(
        dm.property(c[0], "AbsoluteSize"),
        Some(Variant::Vector2(Vector2::new(40., 20.)))
    );
}

#[test]
fn a_rounded_canvas_group_masks_hits_in_its_corners() {
    let (mut dm, parent, c) = scene("CanvasGroup", 100, 100, 1);
    let round = add(&mut dm, "UICorner", parent);
    for name in [
        "TopLeftRadius",
        "TopRightRadius",
        "BottomLeftRadius",
        "BottomRightRadius",
    ] {
        set(&mut dm, round, name, Variant::UDim(UDim::new(0., 30)));
    }
    let elements = layout(&dm, &screens(&dm, false), Vector2::new(800., 600.));
    assert_ne!(gui::hit(&elements, Vector2::new(2., 2.)), Some(c[0]));
    assert_eq!(gui::hit(&elements, Vector2::new(20., 15.)), Some(c[0]));
}

#[test]
fn dragging_content_or_the_bar_scrolls_only_past_the_threshold() {
    let (mut dm, parent, _) = scene("ScrollingFrame", 100, 100, 0);
    set(&mut dm, parent, "CanvasSize", size(0, 400));
    set(&mut dm, parent, "ScrollBarThickness", Variant::Int(10));
    let view = Vector2::new(800., 600.);
    let at = |dm: &DataModel| match dm.property(parent, "CanvasPosition") {
        Some(Variant::Vector2(v)) => v.y,
        _ => 0.,
    };
    let elements = layout(&dm, &screens(&dm, false), view);
    let mut drag = drag_start(&dm, &elements, Vector2::new(50., 80.)).unwrap();
    assert!(!drag.update(&mut dm, Vector2::new(50., 76.)));
    assert_eq!(at(&dm), 0.);
    assert!(drag.update(&mut dm, Vector2::new(50., 50.)));
    assert_eq!(at(&dm), 30.);
    set(
        &mut dm,
        parent,
        "CanvasPosition",
        Variant::Vector2(Vector2::ZERO),
    );
    let elements = layout(&dm, &screens(&dm, false), view);
    let mut bar = drag_start(&dm, &elements, Vector2::new(95., 10.)).unwrap();
    assert!(bar.update(&mut dm, Vector2::new(95., 35.)));
    assert_eq!(at(&dm), 100.);
}

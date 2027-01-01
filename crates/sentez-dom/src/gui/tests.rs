use super::*;

#[test]
fn auto_width_includes_percentage_padding_at_the_final_size() {
    let mut dm = model();
    let root = gui(&mut dm);
    let px = |x, y| UDim2::new(0., x, 0., y);
    let outer = frame(&mut dm, root, px(0, 0), px(0, 40));
    let x = dm
        .db()
        .enum_info(names::AutomaticSize)
        .unwrap()
        .by_name("X")
        .unwrap()
        .value;
    set(
        &mut dm,
        outer,
        names::AutomaticSize,
        Variant::Enum(sentez_types::EnumValue::new(names::AutomaticSize, x)),
    );
    let pad = add(&mut dm, names::UIPadding, outer);
    for side in [names::PaddingLeft, names::PaddingRight] {
        set(
            &mut dm,
            pad,
            side,
            Variant::UDim(sentez_types::UDim::new(0.25, 5)),
        );
    }
    frame(&mut dm, outer, px(0, 0), px(40, 20));
    for width in [320., 1280.] {
        let elements = shown(&dm, width, 300.);
        assert_eq!(elements[0].rect, rect(0., 0., 100., 40.));
        assert_eq!(elements[1].rect, rect(30., 0., 70., 20.));
    }
}

fn model() -> DataModel {
    DataModel::new(sentez_reflection::embedded())
}

#[test]
fn constrained_grid_items_are_centred_without_shrinking_the_cell() {
    let mut dm = model();
    let root = gui(&mut dm);
    let layout = add(&mut dm, names::UIGridLayout, root);
    set(
        &mut dm,
        layout,
        names::CellSize,
        Variant::UDim2(UDim2::new(0., 100, 0., 80)),
    );
    let item = add(&mut dm, names::Frame, root);
    let limit = add(&mut dm, names::UISizeConstraint, item);
    set(
        &mut dm,
        limit,
        names::MaxSize,
        Variant::Vector2(Vector2::new(60., 100.)),
    );
    add(&mut dm, names::UIAspectRatioConstraint, item);
    let elements = layout_and_publish(&mut dm, &[root], Vector2::new(500., 300.));
    assert_eq!(elements[0].rect, rect(20., 10., 80., 70.));
    assert_eq!(
        dm.property(layout, names::AbsoluteCellSize),
        Some(Variant::Vector2(Vector2::new(100., 80.)))
    );
    add(&mut dm, names::UIAspectRatioConstraint, layout);
    let elements = layout_and_publish(&mut dm, &[root], Vector2::new(500., 300.));
    assert_eq!(elements[0].rect, rect(10., 10., 70., 70.));
    assert_eq!(
        dm.property(layout, names::AbsoluteCellSize),
        Some(Variant::Vector2(Vector2::new(80., 80.)))
    );
}

#[test]
fn left_scrollbar_shifts_children_and_both_thumbs_follow_their_tracks() {
    let mut dm = model();
    let root = gui(&mut dm);
    let window = add(&mut dm, names::ScrollingFrame, root);
    let px = |x, y| UDim2::new(0., x, 0., y);
    set(&mut dm, window, names::Size, Variant::UDim2(px(110, 110)));
    set(
        &mut dm,
        window,
        names::CanvasSize,
        Variant::UDim2(px(200, 200)),
    );
    set(&mut dm, window, names::ScrollBarThickness, Variant::Int(10));
    set(&mut dm, window, names::BorderSizePixel, Variant::Int(0));
    let side = names::VerticalScrollBarPosition;
    let left = dm
        .db()
        .enum_info(side)
        .unwrap()
        .by_name("Left")
        .unwrap()
        .value;
    set(
        &mut dm,
        window,
        side,
        Variant::Enum(sentez_types::EnumValue::new(side, left)),
    );
    frame(&mut dm, window, px(0, 0), px(20, 20));
    let items = shown(&dm, 800., 600.);
    assert_eq!(items[1].rect, rect(10., 0., 30., 20.));
    let size = Vector2::new(110., 110.);
    let thumbs = items[0].scroll.unwrap().thumbs(size);
    assert_eq!(thumbs[0], Some(rect(10., 100., 60., 110.)));
    assert_eq!(thumbs[1], Some(rect(0., 0., 10., 50.)));
    let mut drag = drag_start(&dm, &items, Vector2::new(5., 10.)).unwrap();
    assert!(drag.update(&mut dm, Vector2::new(30., 60.)));
    assert_eq!(
        property(&dm, window, names::CanvasPosition),
        Vector2::new(0., 100.)
    );
    let items = shown(&dm, 800., 600.);
    assert_eq!(
        items[0].scroll.unwrap().thumbs(size)[1],
        Some(rect(0., 50., 10., 100.))
    );
    for point in [Vector2::new(105., 60.), Vector2::new(5., 10.)] {
        let mut content = drag_start(&dm, &items, point).unwrap();
        assert!(!content.update(&mut dm, point));
    }
    set(
        &mut dm,
        window,
        names::ScrollBarImageTransparency,
        Variant::Float(1.),
    );
    let items = shown(&dm, 800., 600.);
    assert_eq!(items[0].scroll.unwrap().thumbs(size), [None, None]);
}

#[test]
fn nested_auto_lists_measure_visible_children_and_reanchor_after_resize() {
    let mut dm = model();
    let root = gui(&mut dm);
    let px = |x, y| UDim2::new(0., x, 0., y);
    let outer = frame(&mut dm, root, px(100, 100), px(0, 0));
    set(
        &mut dm,
        outer,
        names::AnchorPoint,
        Variant::Vector2(Vector2::new(0.5, 0.5)),
    );
    let inner = frame(&mut dm, outer, px(0, 0), px(0, 0));
    let xy = dm
        .db()
        .enum_info(names::AutomaticSize)
        .unwrap()
        .by_name("XY")
        .unwrap()
        .value;
    for id in [outer, inner] {
        set(
            &mut dm,
            id,
            names::AutomaticSize,
            Variant::Enum(sentez_types::EnumValue::new(names::AutomaticSize, xy)),
        );
    }
    let pad = add(&mut dm, names::UIPadding, outer);
    set(
        &mut dm,
        pad,
        names::PaddingRight,
        Variant::UDim(sentez_types::UDim::new(0., 10)),
    );
    add(&mut dm, names::UIListLayout, inner);
    let first = frame(&mut dm, inner, px(0, 0), px(30, 10));
    let limit = add(&mut dm, names::UISizeConstraint, first);
    set(
        &mut dm,
        limit,
        names::MinSize,
        Variant::Vector2(Vector2::new(40., 20.)),
    );
    let second = frame(&mut dm, inner, px(0, 0), px(50, 20));
    let elements = shown(&dm, 500., 300.);
    assert_eq!(elements[0].rect, rect(70., 80., 130., 120.));
    assert_eq!(
        elements.iter().find(|e| e.id == second).unwrap().rect.min.y,
        100.
    );
    set(&mut dm, second, names::Visible, Variant::Bool(false));
    assert_eq!(shown(&dm, 500., 300.)[0].rect, rect(75., 90., 125., 110.));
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
    set(
        &mut dm,
        id,
        names::Position,
        Variant::UDim2(UDim2::new(0., 0, 0., -50)),
    );
    assert_eq!(
        hit(&shown(&dm, 800., 600.), Vector2::new(1., 10.)),
        Some(id)
    );
    set(
        &mut dm,
        id,
        names::Position,
        Variant::UDim2(UDim2::default()),
    );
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
fn reenabled_screen_wins_ties_but_display_order_has_priority() {
    let mut dm = model();
    let first = gui(&mut dm);
    let second = gui(&mut dm);
    let size = UDim2::new(0., 50, 0., 50);
    let a = frame(&mut dm, first, UDim2::default(), size);
    let b = frame(&mut dm, second, UDim2::default(), size);
    set(&mut dm, a, names::ZIndex, Variant::Int(50));
    let top = |dm: &DataModel| hit(&shown(dm, 100., 100.), Vector2::new(1., 1.));
    assert_eq!(top(&dm), Some(b));
    set(&mut dm, first, names::Enabled, Variant::Bool(true));
    assert_eq!(top(&dm), Some(b));
    set(&mut dm, first, names::Enabled, Variant::Bool(false));
    set(&mut dm, first, names::Enabled, Variant::Bool(true));
    assert_eq!(top(&dm), Some(a));
    set(&mut dm, second, names::DisplayOrder, Variant::Int(1));
    assert_eq!(top(&dm), Some(b));
}

#[test]
fn clipped_overlay_only_blocks_scrolling_inside_visible_region() {
    let mut dm = model();
    let root = gui(&mut dm);
    let canvas = add(&mut dm, names::ScrollingFrame, root);
    let size = UDim2::new(0., 100, 0., 100);
    set(&mut dm, canvas, names::Size, Variant::UDim2(size));
    set(
        &mut dm,
        canvas,
        names::CanvasSize,
        Variant::UDim2(UDim2::new(0., 0, 0., 200)),
    );
    let panel = frame(&mut dm, root, UDim2::default(), UDim2::new(0., 20, 0., 100));
    set(&mut dm, panel, names::ClipsDescendants, Variant::Bool(true));
    let cover = frame(&mut dm, panel, UDim2::default(), size);
    set(&mut dm, cover, names::Active, Variant::Bool(true));
    let items = shown(&dm, 200., 200.);
    let delta = Vector2::new(0., 20.);
    let blocked = Vector2::new(10., 10.);
    assert!(!scroll(&mut dm, &items, blocked, delta));
    assert!(drag_start(&dm, &items, blocked).is_none());
    assert!(scroll(&mut dm, &items, Vector2::new(30., 10.), delta));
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
fn constrained_size_keeps_position_relative_to_both_parent_axes() {
    let mut dm = model();
    let root = gui(&mut dm);
    let parent = frame(
        &mut dm,
        root,
        UDim2::new(0., 10, 0., 20),
        UDim2::new(0.5, 0, 0.5, 0),
    );
    let child = frame(
        &mut dm,
        parent,
        UDim2::new(0.5, 5, 0.5, -5),
        UDim2::new(0.5, 10, 0.5, -10),
    );
    put(&mut dm, child, names::AnchorPoint, 0.5, 0.5);
    for (mode, small, large) in [
        (
            "RelativeXX",
            rect(110., 70., 320., 260.),
            rect(160., 70., 470., 360.),
        ),
        (
            "RelativeYY",
            rect(135., 95., 295., 235.),
            rect(210., 120., 420., 310.),
        ),
    ] {
        let value = dm
            .db()
            .enum_info(names::SizeConstraint)
            .unwrap()
            .by_name(mode)
            .unwrap()
            .value;
        set(
            &mut dm,
            child,
            names::SizeConstraint,
            Variant::Enum(sentez_types::EnumValue::new(names::SizeConstraint, value)),
        );
        assert_eq!(shown(&dm, 800., 600.)[1].rect, small);
        assert_eq!(shown(&dm, 1200., 800.)[1].rect, large);
    }
}

#[test]
fn automatic_canvas_measures_only_visible_children_against_the_window() {
    let mut dm = model();
    let root = gui(&mut dm);
    let window = add(&mut dm, names::ScrollingFrame, root);
    let pixels = |w, h| Variant::UDim2(UDim2::new(0., w, 0., h));
    set(&mut dm, window, names::Size, pixels(120, 100));
    set(&mut dm, window, names::CanvasSize, pixels(0, 0));
    set(&mut dm, window, names::ScrollBarThickness, Variant::Int(10));
    set(&mut dm, window, names::BorderSizePixel, Variant::Int(0));
    let y = dm
        .db()
        .enum_info(names::AutomaticSize)
        .unwrap()
        .by_name("Y")
        .unwrap()
        .value;
    set(
        &mut dm,
        window,
        names::AutomaticCanvasSize,
        Variant::Enum(sentez_types::EnumValue::new(names::AutomaticSize, y)),
    );
    let nested = add(&mut dm, names::ScrollingFrame, window);
    set(&mut dm, nested, names::Position, pixels(0, 100));
    set(
        &mut dm,
        nested,
        names::Size,
        Variant::UDim2(UDim2::new(0., 80, 0.5, 0)),
    );
    frame(
        &mut dm,
        nested,
        UDim2::new(0., 0, 0., 900),
        UDim2::new(0., 20, 0., 20),
    );
    let viewport = Vector2::new(800., 600.);
    let items = layout_and_publish(&mut dm, &[root], viewport);
    assert_eq!(
        property(&dm, window, names::AbsoluteCanvasSize),
        Vector2::new(120., 150.)
    );
    assert_eq!(
        property(&dm, window, names::AbsoluteWindowSize),
        Vector2::new(110., 100.)
    );
    assert_eq!(
        extent(items.iter().find(|e| e.id == nested).unwrap().rect).y,
        50.
    );
    set(&mut dm, nested, names::Visible, Variant::Bool(false));
    layout_and_publish(&mut dm, &[root], viewport);
    assert_eq!(
        property(&dm, window, names::AbsoluteCanvasSize),
        Vector2::new(120., 100.)
    );
}

#[test]
fn horizontal_canvas_uses_parent_scale_and_blocks_vertical_input() {
    let mut dm = model();
    let root = gui(&mut dm);
    let parent = frame(
        &mut dm,
        root,
        UDim2::new(0., 0, 0., 0),
        UDim2::new(0., 400, 0., 300),
    );
    let window = add(&mut dm, names::ScrollingFrame, parent);
    set(
        &mut dm,
        window,
        names::Size,
        Variant::UDim2(UDim2::new(0., 100, 0., 100)),
    );
    set(
        &mut dm,
        window,
        names::CanvasSize,
        Variant::UDim2(UDim2::new(0.5, 0, 1., 0)),
    );
    let x = dm
        .db()
        .enum_info(names::ScrollingDirection)
        .unwrap()
        .by_name("X")
        .unwrap()
        .value;
    set(
        &mut dm,
        window,
        names::ScrollingDirection,
        Variant::Enum(sentez_types::EnumValue::new(names::ScrollingDirection, x)),
    );
    let items = shown(&dm, 800., 600.);
    let state = items
        .iter()
        .find(|e| e.id == window)
        .unwrap()
        .scroll
        .unwrap();
    assert_eq!(state.canvas, Vector2::new(200., 300.));
    assert_eq!(state.room, Vector2::new(100., 0.));
    let at = Vector2::new(10., 10.);
    assert!(scroll(&mut dm, &items, at, Vector2::new(0., 30.)));
    assert_eq!(
        property(&dm, window, names::CanvasPosition),
        Vector2::new(30., 0.)
    );
    let mut drag = drag_start(&dm, &items, at).unwrap();
    assert!(!drag.update(&mut dm, Vector2::new(10., 70.)));
}

#[test]
fn wheel_at_nested_boundary_moves_the_outer_canvas() {
    let mut dm = model();
    let root = gui(&mut dm);
    let outer = add(&mut dm, names::ScrollingFrame, root);
    let inner = add(&mut dm, names::ScrollingFrame, outer);
    for id in [outer, inner] {
        set(
            &mut dm,
            id,
            names::Size,
            Variant::UDim2(UDim2::new(0., 100, 0., 100)),
        );
        set(
            &mut dm,
            id,
            names::CanvasSize,
            Variant::UDim2(UDim2::new(0., 0, 0., 200)),
        );
    }
    put(&mut dm, inner, names::CanvasPosition, 0., 100.);
    let items = shown(&dm, 800., 600.);
    assert!(scroll(
        &mut dm,
        &items,
        Vector2::new(5., 5.),
        Vector2::new(0., 20.)
    ));
    assert_eq!(
        property(&dm, outer, names::CanvasPosition),
        Vector2::new(0., 20.)
    );
    assert_eq!(
        property(&dm, inner, names::CanvasPosition),
        Vector2::new(0., 100.)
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

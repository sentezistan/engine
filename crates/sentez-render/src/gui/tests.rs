use super::*;
use sentez_types::{Color3, UDim2};

#[test]
fn nested_groups_fade_the_composite_once_and_leave_siblings_untouched() {
    check_group_composite(false);
}

#[test]
fn rounded_groups_clip_after_compositing_overlapping_children() {
    check_group_composite(true);
}

fn check_group_composite(rounded: bool) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let gui = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(gui, Some(starter)).unwrap();
    let mut add = |class: &str, parent| {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        dm.set_property(
            id,
            names::Size,
            Variant::UDim2(UDim2::new(0., 100, 0., 100)),
        )
        .unwrap();
        id
    };
    let outer = add(names::CanvasGroup, gui);
    let inner = add(names::CanvasGroup, outer);
    let lower = add(names::Frame, inner);
    let upper = add(names::Frame, inner);
    let sibling = add(names::Frame, gui);
    if rounded {
        let corner = dm.create(names::UICorner).unwrap();
        dm.set_parent(corner, Some(outer)).unwrap();
        dm.set_property(
            corner,
            names::CornerRadius,
            Variant::UDim(sentez_types::UDim::new(0., 20)),
        )
        .unwrap();
    }
    for id in [outer, inner] {
        dm.set_property(id, names::GroupTransparency, Variant::Float(0.5))
            .unwrap();
        dm.set_property(id, names::BackgroundTransparency, Variant::Float(1.))
            .unwrap();
    }
    for id in [lower, upper, sibling] {
        dm.set_property(
            id,
            names::BackgroundColor3,
            Variant::Color3(Color3::new(1., 1., 1.)),
        )
        .unwrap();
        dm.set_property(id, names::BackgroundTransparency, Variant::Float(0.))
            .unwrap();
    }
    dm.set_property(
        outer,
        names::GroupColor3,
        Variant::Color3(Color3::new(1., 0., 0.)),
    )
    .unwrap();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.));
    let ctx = egui::Context::default();
    let output = ctx.run(egui::RawInput::default(), |ctx| {
        paint(
            &ctx.layer_painter(egui::LayerId::background()),
            screen,
            &dm,
            false,
        );
    });
    let mesh = output
        .shapes
        .iter()
        .find_map(|s| match &s.shape {
            egui::Shape::Mesh(m) => Some(m),
            _ => None,
        })
        .unwrap();
    assert!(!mesh.vertices.is_empty());
    if rounded {
        assert!(mesh.vertices.iter().all(|v| v.pos.x + v.pos.y > 1.));
    }
    assert!(mesh.vertices.iter().any(|v| v.pos.x < 1.));
    assert!(mesh
        .vertices
        .iter()
        .all(|v| v.color.to_array() == [64, 0, 0, 64]));
    assert!(output
        .shapes
        .iter()
        .any(|s| matches!(&s.shape,egui::Shape::Rect(r) if r.fill==Color32::WHITE)));
}

#[test]
fn a_clipped_child_is_never_drawn_outside_its_parent_on_two_screens() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let mut add = |class: &str, parent| {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        id
    };
    let gui = add(names::ScreenGui, starter);
    let outer = add(names::Frame, gui);
    let inner = add(names::Frame, outer);
    for (id, size) in [(outer, 0.25), (inner, 3.0)] {
        let size = UDim2::new(size, 0, size, 0);
        dm.set_property(id, names::Size, Variant::UDim2(size))
            .unwrap();
    }
    dm.set_property(outer, names::ClipsDescendants, Variant::Bool(true))
        .unwrap();
    let red = Color3::new(1.0, 0.0, 0.0);
    dm.set_property(inner, names::BackgroundColor3, Variant::Color3(red))
        .unwrap();
    for (width, height) in [(800.0, 600.0), (1280.0, 720.0)] {
        let screen = Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(width, height));
        let ctx = egui::Context::default();
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            paint(&painter, screen, &dm, false);
        });
        let drawn: Vec<Rect> = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(r) if r.fill == Color32::RED => {
                    Some(r.rect.intersect(clipped.clip_rect))
                }
                _ => None,
            })
            .collect();
        let parent = Rect::from_min_size(screen.min, egui::vec2(width, height) / 4.0);
        assert_eq!(drawn, [parent]);
    }
}

#[test]
fn nested_canvas_groups_round_off_text_with_every_ancestor_mask() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let mut add = |class: &str, parent| {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        id
    };
    let gui = add(names::ScreenGui, starter);
    let outer = add(names::CanvasGroup, gui);
    let outer_corner = add(names::UICorner, outer);
    let inner = add(names::CanvasGroup, outer);
    let inner_corner = add(names::UICorner, inner);
    let label = add(names::TextLabel, inner);
    for (id, size) in [
        (outer, UDim2::new(0.0, 200, 0.0, 200)),
        (inner, UDim2::new(1.0, 0, 1.0, 0)),
        (label, UDim2::new(1.0, 0, 1.0, 0)),
    ] {
        dm.set_property(id, names::Size, Variant::UDim2(size))
            .unwrap();
    }
    for (id, radius) in [(outer_corner, 100), (inner_corner, 10)] {
        let radius = sentez_types::UDim {
            scale: 0.0,
            offset: radius,
        };
        dm.set_property(id, names::CornerRadius, Variant::UDim(radius))
            .unwrap();
    }
    for (name, value) in [
        (names::Text, Variant::String("W".repeat(40))),
        (names::TextSize, Variant::Float(24.0)),
        (names::TextWrapped, Variant::Bool(true)),
    ] {
        dm.set_property(label, name, value).unwrap();
    }
    let elements = layout(&dm, &screens(&dm, false), Vector2::new(800.0, 600.0));
    let label = elements.iter().find(|e| e.id == label).unwrap();
    assert_eq!(label.masks.len(), 2);
    // Only the outer group itself still answers in its cut-off corner.
    let corner = sentez_dom::gui::hit(&elements, Vector2::new(3.0, 3.0));
    assert_eq!(corner, Some(outer));
    let ctx = egui::Context::default();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
    let output = ctx.run(egui::RawInput::default(), |ctx| {
        let painter = ctx.layer_painter(egui::LayerId::background());
        paint(&painter, screen, &dm, false);
    });
    let drawn: Vec<egui::Pos2> = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => Some(mesh.vertices.iter().map(|v| v.pos)),
            egui::Shape::Text(_) => panic!("text escaped the mask"),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(!drawn.is_empty());
    for point in drawn {
        assert!(
            point.distance(egui::pos2(100.0, 100.0)) <= 100.01,
            "{point:?} is outside the outer corner"
        );
    }
}

#[test]
fn an_empty_text_box_shows_its_placeholder() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let gui = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(gui, Some(starter)).unwrap();
    let field = dm.create(names::TextBox).unwrap();
    dm.set_parent(field, Some(gui)).unwrap();
    dm.set_property(
        field,
        names::PlaceholderText,
        Variant::String("Your name".into()),
    )
    .unwrap();
    let drawn = |dm: &DataModel| -> Vec<String> {
        let ctx = egui::Context::default();
        let screen = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let output = ctx.run(egui::RawInput::default(), |ctx| {
            let painter = ctx.layer_painter(egui::LayerId::background());
            paint(&painter, screen, dm, false);
        });
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    };
    for (text, expected) in [("", "Your name"), ("Ada", "Ada")] {
        dm.set_property(field, names::Text, Variant::String(text.into()))
            .unwrap();
        assert_eq!(drawn(&dm), [expected]);
    }
}

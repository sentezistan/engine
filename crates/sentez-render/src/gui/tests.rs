use super::*;
use sentez_types::{Color3, UDim2};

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

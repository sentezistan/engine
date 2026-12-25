//! Paints screen GUI from `sentez_dom::gui`, shared by the editor viewport and the player.

use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, Painter, Rect};
use sentez_dom::gui::{layout, screens, Element};
use sentez_dom::DataModel;
use sentez_types::{names, InstanceId, Vector2};

fn color(dm: &DataModel, id: InstanceId, color: &str, transparency: &str) -> Color32 {
    let [r, g, b] = dm
        .property(id, color)
        .and_then(|v| v.as_color3())
        .unwrap_or_default()
        .to_rgb8();
    let transparency = dm
        .property(id, transparency)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    Color32::from_rgb(r, g, b).gamma_multiply((1.0 - transparency).clamp(0.0, 1.0))
}

fn alignment(dm: &DataModel, id: InstanceId, property: &str, enumeration: &str) -> Align {
    let name = dm
        .property(id, property)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info(enumeration)?.by_value(v))
        .map(|item| item.name.as_str());
    match name {
        Some("Left" | "Top") => Align::Min,
        Some("Right" | "Bottom") => Align::Max,
        _ => Align::Center,
    }
}

/// Position of the alignment anchor between `low` and `high`.
fn along(align: Align, low: f32, high: f32) -> f32 {
    match align {
        Align::Min => low,
        Align::Center => (low + high) / 2.0,
        Align::Max => high,
    }
}

fn text(painter: &Painter, dm: &DataModel, id: InstanceId, bounds: Rect) {
    let Some(value) = dm.property(id, names::Text) else {
        return;
    };
    let Some(value) = value.as_str().filter(|t| !t.is_empty()) else {
        return;
    };
    let size = dm
        .property(id, names::TextSize)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    if size < 1.0 {
        return;
    }
    let wrapped = dm
        .property(id, names::TextWrapped)
        .and_then(|v| v.as_bool())
        .unwrap_or_default();
    let tint = color(dm, id, names::TextColor3, names::TextTransparency);
    let wrap = if wrapped {
        bounds.width()
    } else {
        f32::INFINITY
    };
    let mut job = LayoutJob::simple(value.to_owned(), FontId::proportional(size), tint, wrap);
    job.halign = alignment(dm, id, names::TextXAlignment, "TextXAlignment");
    let x = along(job.halign, bounds.left(), bounds.right());
    let vertical = alignment(dm, id, names::TextYAlignment, "TextYAlignment");
    let galley = painter.ctx().fonts(|f| f.layout_job(job));
    let height = galley.size().y;
    let y = along(vertical, bounds.top(), bounds.bottom() - height);
    painter.galley(egui::pos2(x, y), galley, tint);
}

fn element(painter: &Painter, origin: egui::Vec2, dm: &DataModel, e: &Element) {
    let label = dm.is_a(e.id, names::TextLabel) || dm.is_a(e.id, names::TextButton);
    if !label && !dm.is_a(e.id, names::Frame) {
        return;
    }
    let screen = |r: sentez_types::Rect| {
        Rect::from_min_max(egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.max.y))
            .translate(origin)
    };
    let clip = screen(e.clip);
    if !clip.is_positive() {
        return;
    }
    let painter = painter.with_clip_rect(clip);
    let bounds = screen(e.rect);
    let fill = color(
        dm,
        e.id,
        names::BackgroundColor3,
        names::BackgroundTransparency,
    );
    if bounds.is_positive() && fill != Color32::TRANSPARENT {
        painter.rect_filled(bounds, 0.0, fill);
    }
    if label {
        text(&painter, dm, e.id, bounds);
    }
}

/// Lays the screen GUI out over `rect` and paints frames, labels and buttons back to front.
pub fn paint(painter: &Painter, rect: Rect, dm: &DataModel, playing: bool) {
    let size = Vector2::new(rect.width(), rect.height());
    paint_elements(painter, rect, dm, &layout(dm, &screens(dm, playing), size));
}
pub fn paint_elements(painter: &Painter, rect: Rect, dm: &DataModel, elements: &[Element]) {
    for e in elements {
        element(painter, rect.min.to_vec2(), dm, e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::{Color3, UDim2, Variant};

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
}

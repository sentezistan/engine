//! Paints screen GUI from `sentez_dom::gui`, shared by the editor viewport and the player.

use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, Painter, Rect};
use sentez_dom::gui::{layout, screens, Element};
use sentez_dom::DataModel;
use sentez_types::{names, InstanceId, Variant, Vector2};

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

/// Where `Image` paths are looked up; the host sets it before painting.
pub fn set_assets(ctx: &egui::Context, assets: Option<&std::path::Path>) {
    let assets = assets.map(std::path::Path::to_path_buf);
    ctx.data_mut(|d| d.insert_temp(assets_key(), assets));
}

fn assets_key() -> egui::Id {
    egui::Id::new("gui-assets")
}

/// The decoded image, kept (also when missing) so a file is read once per content id.
fn texture(ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
    let assets: Option<std::path::PathBuf> =
        ctx.data(|d| d.get_temp(assets_key())).unwrap_or_default();
    let key = egui::Id::new(("gui-image", &assets, id));
    if let Some(known) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(key)) {
        return known;
    }
    let loaded = crate::surface::load_image(id, assets.as_deref()).map(|image| {
        let rgba = image.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
        ctx.load_texture(id, image, egui::TextureOptions::LINEAR)
    });
    ctx.data_mut(|d| d.insert_temp(key, loaded.clone()));
    loaded
}

/// Outline of `rect` with the given corner radii, clockwise from the top left.
fn rounded(rect: Rect, radius: [f32; 4]) -> Vec<egui::Pos2> {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let inward = [(1., 1.), (-1., 1.), (-1., -1.), (1., -1.)];
    let mut points = Vec::new();
    for i in 0..4 {
        let r = radius[i];
        if r <= 0. {
            points.push(corners[i]);
            continue;
        }
        let center = corners[i] + egui::vec2(inward[i].0, inward[i].1) * r;
        let steps = sentez_dom::gui::corner_segments().max(1);
        for step in 0..=steps {
            let turn =
                (i as f32 + 2. + f32::from(step) / f32::from(steps)) * std::f32::consts::FRAC_PI_2;
            points.push(center + egui::vec2(turn.cos(), turn.sin()) * r);
        }
    }
    points
}

#[derive(Clone, Copy)]
struct Corner {
    pos: egui::Pos2,
    at: egui::Pos2,
}

/// Cuts a convex polygon by a convex clockwise outline, carrying texture coordinates along.
fn cut(mut polygon: Vec<Corner>, outline: &[egui::Pos2]) -> Vec<Corner> {
    for (i, &a) in outline.iter().enumerate() {
        let edge = outline[(i + 1) % outline.len()] - a;
        if edge.length_sq() == 0. {
            continue;
        }
        let side = |p: egui::Pos2| edge.x * (p.y - a.y) - edge.y * (p.x - a.x);
        let mut kept = Vec::with_capacity(polygon.len() + 1);
        for (k, &current) in polygon.iter().enumerate() {
            let next = polygon[(k + 1) % polygon.len()];
            let (d0, d1) = (side(current.pos), side(next.pos));
            if d0 >= 0. {
                kept.push(current);
            }
            if (d0 >= 0.) != (d1 >= 0.) {
                let t = d0 / (d0 - d1);
                kept.push(Corner {
                    pos: current.pos + (next.pos - current.pos) * t,
                    at: current.at + (next.at - current.at) * t,
                });
            }
        }
        polygon = kept;
    }
    polygon
}

fn quad(target: Rect, source: Rect) -> Vec<Corner> {
    [
        (target.left_top(), source.left_top()),
        (target.right_top(), source.right_top()),
        (target.right_bottom(), source.right_bottom()),
        (target.left_bottom(), source.left_bottom()),
    ]
    .map(|(pos, at)| Corner { pos, at })
    .to_vec()
}

/// The pieces of a `ScaleType.Slice` image: fixed corners, stretched edges and centre.
fn sliced(bounds: Rect, source: Rect, center: Rect, scale: f32) -> Vec<(Rect, Rect)> {
    let near = (center.min - egui::Pos2::ZERO).max(egui::Vec2::ZERO);
    let far = (source.size() - center.max.to_vec2()).max(egui::Vec2::ZERO);
    // Borders that do not fit shrink together so they never overlap.
    let total = (near + far) * scale;
    let fit = (bounds.width() / total.x)
        .min(bounds.height() / total.y)
        .min(1.);
    let scale = scale * if fit.is_finite() { fit } else { 1. };
    let xs = [
        bounds.left(),
        bounds.left() + near.x * scale,
        bounds.right() - far.x * scale,
        bounds.right(),
    ];
    let ys = [
        bounds.top(),
        bounds.top() + near.y * scale,
        bounds.bottom() - far.y * scale,
        bounds.bottom(),
    ];
    let us = [
        source.left(),
        source.left() + near.x,
        source.right() - far.x,
        source.right(),
    ];
    let vs = [
        source.top(),
        source.top() + near.y,
        source.bottom() - far.y,
        source.bottom(),
    ];
    let mut pieces = Vec::new();
    for y in 0..3 {
        for x in 0..3 {
            let target =
                Rect::from_min_max(egui::pos2(xs[x], ys[y]), egui::pos2(xs[x + 1], ys[y + 1]));
            let from =
                Rect::from_min_max(egui::pos2(us[x], vs[y]), egui::pos2(us[x + 1], vs[y + 1]));
            if target.is_positive() {
                pieces.push((target, from));
            }
        }
    }
    pieces
}

/// Repeats `source` in `tile` sized steps over `bounds`; only tiles inside `visible` are built.
fn tiled(bounds: Rect, source: Rect, tile: egui::Vec2, visible: Rect) -> Vec<(Rect, Rect)> {
    let mut pieces = Vec::new();
    if tile.x < 1. || tile.y < 1. {
        return pieces;
    }
    let shown = bounds.intersect(visible);
    if !shown.is_positive() {
        return pieces;
    }
    let first = ((shown.min - bounds.min) / tile).floor();
    let last = ((shown.max - bounds.min) / tile).ceil();
    for row in first.y as u32..last.y as u32 {
        for column in first.x as u32..last.x as u32 {
            let min = bounds.min + tile * egui::vec2(column as f32, row as f32);
            let whole = Rect::from_min_size(min, tile);
            let target = whole.intersect(bounds);
            if target.is_positive() {
                let part = source.size() * (target.size() / tile);
                pieces.push((target, Rect::from_min_size(source.min, part)));
            }
        }
    }
    pieces
}

fn image(painter: &Painter, dm: &DataModel, e: &Element, bounds: Rect, mask: &[egui::Pos2]) {
    let Some(Variant::Content(id) | Variant::String(id)) = dm.property(e.id, names::Image) else {
        return;
    };
    let tint = color(dm, e.id, names::ImageColor3, names::ImageTransparency);
    if id.is_empty() || tint == Color32::TRANSPARENT || !bounds.is_positive() {
        return;
    }
    let Some(texture) = texture(painter.ctx(), &id) else {
        return;
    };
    let pixels = texture.size_vec2();
    let vector = |name| match dm.property(e.id, name) {
        Some(Variant::Vector2(v)) => egui::vec2(v.x, v.y),
        _ => egui::Vec2::ZERO,
    };
    let region = vector(names::ImageRectSize);
    let mut source = if region.x > 0. && region.y > 0. {
        Rect::from_min_size(vector(names::ImageRectOffset).to_pos2(), region)
    } else {
        Rect::from_min_size(egui::Pos2::ZERO, pixels)
    };
    let scale_type = dm
        .property(e.id, names::ScaleType)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info("ScaleType")?.by_value(v))
        .map(|item| item.name.as_str());
    let ratio = bounds.size() / source.size();
    let mut target = bounds;
    let pieces = match scale_type {
        Some("Slice") => {
            let center = match dm.property(e.id, names::SliceCenter) {
                Some(Variant::Rect(r)) => {
                    Rect::from_min_max(egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.max.y))
                }
                _ => Rect::ZERO,
            };
            let scale = dm
                .property(e.id, names::SliceScale)
                .and_then(|v| v.as_f64())
                .unwrap_or_default() as f32;
            sliced(bounds, source, center, scale.max(0.))
        }
        Some("Tile") => {
            let tile = match dm.property(e.id, names::TileSize) {
                Some(Variant::UDim2(v)) => v.resolve(Vector2::new(bounds.width(), bounds.height())),
                _ => Vector2::new(bounds.width(), bounds.height()),
            };
            tiled(
                bounds,
                source,
                egui::vec2(tile.x, tile.y),
                painter.clip_rect(),
            )
        }
        other => {
            if other == Some("Fit") {
                target = Rect::from_center_size(bounds.center(), source.size() * ratio.min_elem());
            } else if other == Some("Crop") {
                source = Rect::from_center_size(source.center(), bounds.size() / ratio.max_elem());
            }
            vec![(target, source)]
        }
    };
    let radius = if target == bounds { e.radius } else { [0.; 4] };
    let outline = (radius != [0.; 4]).then(|| rounded(target, radius));
    let mut mesh = egui::Mesh::with_texture(texture.id());
    for (to, from) in pieces {
        let mut polygon = quad(to, from);
        if let Some(outline) = &outline {
            polygon = cut(polygon, outline);
        }
        if !mask.is_empty() {
            polygon = cut(polygon, mask);
        }
        let first = mesh.vertices.len() as u32;
        for c in &polygon {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: c.pos,
                uv: (c.at.to_vec2() / pixels).to_pos2(),
                color: tint,
            });
        }
        for i in 2..polygon.len() as u32 {
            mesh.indices.extend([first, first + i - 1, first + i]);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn scroll_bars(painter: &Painter, dm: &DataModel, e: &Element, bounds: Rect) {
    let Some(scroll) = e.scroll else {
        return;
    };
    let thickness = dm
        .property(e.id, names::ScrollBarThickness)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    let tint = color(
        dm,
        e.id,
        names::ScrollBarImageColor3,
        names::ScrollBarImageTransparency,
    );
    if thickness <= 0. {
        return;
    }
    let canvas = egui::vec2(scroll.canvas.x, scroll.canvas.y);
    let at = egui::vec2(scroll.position.x, scroll.position.y);
    let shown = bounds.size() / canvas;
    if canvas.y > bounds.height() {
        let min = egui::pos2(bounds.right() - thickness, bounds.top() + at.y * shown.y);
        let size = egui::vec2(thickness, bounds.height() * shown.y);
        painter.rect_filled(Rect::from_min_size(min, size), thickness / 2., tint);
    }
    if canvas.x > bounds.width() {
        let min = egui::pos2(bounds.left() + at.x * shown.x, bounds.bottom() - thickness);
        let size = egui::vec2(bounds.width() * shown.x, thickness);
        painter.rect_filled(Rect::from_min_size(min, size), thickness / 2., tint);
    }
}

fn element(painter: &Painter, origin: egui::Vec2, dm: &DataModel, e: &Element) {
    let label = dm.is_a(e.id, names::TextLabel)
        || dm.is_a(e.id, names::TextButton)
        || dm.is_a(e.id, names::TextBox);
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
    let mask = e
        .mask
        .map(|m| rounded(screen(m.rect), m.radius))
        .unwrap_or_default();
    if bounds.is_positive() && fill != Color32::TRANSPARENT {
        if !mask.is_empty() {
            let outline = rounded(bounds, e.radius);
            let polygon = outline.iter().map(|&pos| Corner { pos, at: pos }).collect();
            let points = cut(polygon, &mask).iter().map(|c| c.pos).collect();
            painter.add(egui::Shape::convex_polygon(
                points,
                fill,
                egui::Stroke::NONE,
            ));
        } else if e.radius == [0.; 4] {
            painter.rect_filled(bounds, 0.0, fill);
        } else {
            let outline = rounded(bounds, e.radius);
            painter.add(egui::Shape::convex_polygon(
                outline,
                fill,
                egui::Stroke::NONE,
            ));
        }
    }
    if dm.is_a(e.id, names::ImageLabel) || dm.is_a(e.id, names::ImageButton) {
        image(&painter, dm, e, bounds, &mask);
    }
    if label {
        text(&painter, dm, e.id, bounds);
    }
}

/// Lays the screen GUI out over `rect` and paints it back to front.
pub fn paint(painter: &Painter, rect: Rect, dm: &DataModel, playing: bool) {
    let size = Vector2::new(rect.width(), rect.height());
    paint_elements(painter, rect, dm, &layout(dm, &screens(dm, playing), size));
}
pub fn paint_elements(painter: &Painter, rect: Rect, dm: &DataModel, elements: &[Element]) {
    for e in elements {
        element(painter, rect.min.to_vec2(), dm, e);
    }
    for e in elements.iter().filter(|e| e.scroll.is_some()) {
        let screen = |r: sentez_types::Rect| {
            Rect::from_min_max(egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.max.y))
                .translate(rect.min.to_vec2())
        };
        let clip = screen(e.clip);
        if clip.is_positive() {
            scroll_bars(&painter.with_clip_rect(clip), dm, e, screen(e.rect));
        }
    }
}

#[cfg(test)]
mod tests {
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
}

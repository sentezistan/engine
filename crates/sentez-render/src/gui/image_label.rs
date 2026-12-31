//! Image painting for `ImageLabel` and `ImageButton`.

use super::*;

/// Where `Image` paths are looked up; the host sets it before painting.
pub fn set_assets(ctx: &egui::Context, assets: Option<&std::path::Path>) {
    crate::image_cache::begin_frame(ctx);
    font_face::set_root(ctx, assets);
    let assets = assets.map(std::path::Path::to_path_buf);
    ctx.data_mut(|d| d.insert_temp(assets_key(), assets));
}

pub(super) fn assets_key() -> egui::Id {
    egui::Id::new("gui-assets")
}

pub fn texture(ctx: &egui::Context, id: &str) -> Option<egui::TextureHandle> {
    texture_at(ctx, id, std::time::Instant::now())
}

fn texture_at(
    ctx: &egui::Context,
    id: &str,
    now: std::time::Instant,
) -> Option<egui::TextureHandle> {
    let assets: Option<std::path::PathBuf> =
        ctx.data(|d| d.get_temp(assets_key())).unwrap_or_default();
    crate::image_cache::texture(ctx, id, assets.as_deref(), false, now)
}

#[test]
fn missing_and_replaced_images_reload_in_place() {
    use std::time::{Duration, Instant};
    let dir = std::env::temp_dir().join(format!(
        "sentez-image-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let ctx = egui::Context::default();
    crate::image_cache::synchronous_images(&ctx);
    set_assets(&ctx, Some(&dir));
    let path = dir.join("local.png");
    let id = format!("{}local.png", sentez_types::asset_id::project_prefix());
    let mut now = Instant::now();
    assert!(texture_at(&ctx, &id, now).is_none());
    for side in [2, 16] {
        image::RgbaImage::new(side, side).save(&path).unwrap();
        now += Duration::from_millis(crate::mesh_part::POLICY.refresh_ms);
        assert_eq!(
            texture_at(&ctx, &id, now).unwrap().size(),
            [side as usize; 2]
        );
    }
    let interactive = egui::Context::default();
    set_assets(&interactive, Some(&dir));
    assert!(texture_at(&interactive, &id, now).is_none());
    let deadline = Instant::now() + Duration::from_secs(10);
    let loaded = loop {
        if let Some(handle) = texture_at(&interactive, &id, now) {
            break handle;
        }
        assert!(Instant::now() < deadline, "background image load timed out");
        std::thread::sleep(Duration::from_millis(5));
    };
    assert_eq!(loaded.size(), [16, 16]);
    assert_eq!(
        texture_at(&interactive, &id, now).unwrap().id(),
        loaded.id()
    );
    std::fs::remove_file(path).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

/// The pieces of a `ScaleType.Slice` image: fixed corners, stretched edges and centre.
pub(super) fn sliced(bounds: Rect, source: Rect, center: Rect, scale: f32) -> Vec<(Rect, Rect)> {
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
pub(super) fn tiled(
    bounds: Rect,
    source: Rect,
    tile: egui::Vec2,
    visible: Rect,
) -> Vec<(Rect, Rect)> {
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

pub(super) fn image(
    painter: &Painter,
    dm: &DataModel,
    e: &Element,
    bounds: Rect,
    mask: &[egui::Pos2],
    group: Tint,
) {
    let Some(Variant::Content(id) | Variant::String(id)) = dm.property(e.id, names::Image) else {
        return;
    };
    let tint = group.apply(color(
        dm,
        e.id,
        names::ImageColor3,
        names::ImageTransparency,
    ));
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

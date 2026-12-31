//! Text painting for `TextLabel`, `TextButton` and `TextBox`.

use super::*;

pub fn text_style(dm: &DataModel, id: InstanceId) -> (Color32, Align, Align) {
    let (color, x, y) = base_style(dm, id);
    (Tint::for_field(dm, id).apply(color), x, y)
}

pub(super) fn base_style(dm: &DataModel, id: InstanceId) -> (Color32, Align, Align) {
    (
        color(dm, id, names::TextColor3, names::TextTransparency),
        alignment(dm, id, names::TextXAlignment, "TextXAlignment"),
        alignment(dm, id, names::TextYAlignment, "TextYAlignment"),
    )
}
/// What an empty `TextBox` shows in place of its `Text`, and in which colour.
pub fn placeholder(dm: &DataModel, id: InstanceId) -> Option<(String, Color32)> {
    base_placeholder(dm, id).map(|(hint, color)| (hint, Tint::for_field(dm, id).apply(color)))
}

pub(super) fn base_placeholder(dm: &DataModel, id: InstanceId) -> Option<(String, Color32)> {
    let Variant::String(text) = dm.property(id, names::PlaceholderText)? else {
        return None;
    };
    let tint = color(dm, id, names::PlaceholderColor3, names::TextTransparency);
    (!text.is_empty()).then_some((text, tint))
}
pub(super) fn text(
    painter: &Painter,
    dm: &DataModel,
    id: InstanceId,
    bounds: Rect,
    mask: &[egui::Pos2],
    group: Tint,
) {
    let Some(layout) = text_layout::measure(painter.ctx(), dm, id, bounds.size(), group) else {
        return;
    };
    let galley = layout.galley;
    let vertical = layout.vertical;
    let tint = layout.color;
    let x = along(galley.job.halign, bounds.left(), bounds.right());
    let height = galley.size().y;
    let y = along(vertical, bounds.top(), bounds.bottom() - height);
    let at = egui::pos2(x, y);
    if layout
        .ink
        .iter()
        .any(|ink| ink.bold || ink.stroke.is_some())
    {
        painter.add(egui::Shape::mesh(cut_glyphs(
            painter.ctx(),
            &galley,
            at,
            mask,
            Some(&layout.ink),
        )));
    }
    if mask.is_empty() || encloses(mask, galley.mesh_bounds.translate(at.to_vec2())) {
        painter.galley(at, galley, tint);
    } else {
        painter.add(egui::Shape::mesh(cut_glyphs(
            painter.ctx(),
            &galley,
            at,
            mask,
            None,
        )));
    }
}

/// The galley as a mesh over the font atlas, each triangle cut to `mask`.
fn cut_glyphs(
    ctx: &egui::Context,
    galley: &egui::Galley,
    at: egui::Pos2,
    mask: &[egui::Pos2],
    ink: Option<&[text_layout::Ink]>,
) -> egui::Mesh {
    let atlas = ctx.fonts(|f| f.font_image_size());
    let atlas = egui::vec2(atlas[0] as f32, atlas[1] as f32);
    let mut out = egui::Mesh::default();
    let pixel = 1. / ctx.pixels_per_point();
    for row in &galley.rows {
        let mesh = &row.visuals.mesh;
        let glyphs = ink.map(|sections| {
            row.glyphs
                .iter()
                .filter(|g| !g.uv_rect.is_nothing())
                .map(|g| {
                    sections
                        .get(g.section_index as usize)
                        .copied()
                        .unwrap_or_default()
                })
                .collect::<Vec<_>>()
        });
        let mut indices = mesh.indices.iter().copied();
        while let (Some(a), Some(b), Some(c)) = (indices.next(), indices.next(), indices.next()) {
            let effect = if let Some(glyphs) = &glyphs {
                let range = &row.visuals.glyph_vertex_range;
                let vertex = a as usize;
                if !range.contains(&vertex) {
                    continue;
                }
                let Some(ink) = glyphs.get((vertex - range.start) / 4) else {
                    continue;
                };
                if !ink.bold && ink.stroke.is_none() {
                    continue;
                }
                Some(ink)
            } else {
                None
            };
            let mut color = Color32::TRANSPARENT;
            let triangle = [a, b, c].map(|i| {
                let vertex = mesh.vertices[i as usize];
                color = vertex.color;
                Corner {
                    pos: at + vertex.pos.to_vec2(),
                    at: (vertex.uv.to_vec2() / atlas).to_pos2(),
                }
            });
            let mut emit = |offset: egui::Vec2, color: Color32| {
                let points = triangle.map(|p| Corner {
                    pos: p.pos + offset,
                    ..p
                });
                if mask.is_empty() {
                    let first = out.vertices.len() as u32;
                    out.vertices.extend(points.map(|p| egui::epaint::Vertex {
                        pos: p.pos,
                        uv: p.at,
                        color,
                    }));
                    out.indices.extend([first, first + 1, first + 2]);
                    return;
                }
                let polygon = cut(points.to_vec(), mask);
                let first = out.vertices.len() as u32;
                for c in &polygon {
                    out.vertices.push(egui::epaint::Vertex {
                        pos: c.pos,
                        uv: c.at,
                        color,
                    });
                }
                for i in 2..polygon.len() as u32 {
                    out.indices.extend([first, first + i - 1, first + i]);
                }
            };
            if let Some(ink) = effect {
                if let Some(stroke) = ink.stroke {
                    for x in -1..=1 {
                        for y in -1..=1 {
                            if x != 0 || y != 0 {
                                let radius = if x != 0 && y != 0 {
                                    stroke.width * ink.join.diagonal()
                                } else {
                                    stroke.width
                                };
                                emit(egui::vec2(x as f32, y as f32) * radius, stroke.color);
                            }
                        }
                    }
                }
                if ink.bold {
                    emit(egui::vec2(pixel, 0.), color);
                }
            } else {
                emit(egui::Vec2::ZERO, color);
            }
        }
    }
    out
}

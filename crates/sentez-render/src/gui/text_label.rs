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
    if layout.bold.contains(&true) {
        // A second ink pass keeps synthetic weight local to the tagged glyphs.
        let offset = egui::vec2(1. / painter.ctx().pixels_per_point(), 0.);
        painter.add(egui::Shape::mesh(cut_glyphs(
            painter.ctx(),
            &galley,
            at + offset,
            mask,
            Some(&layout.bold),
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
    bold: Option<&[bool]>,
) -> egui::Mesh {
    let atlas = ctx.fonts(|f| f.font_image_size());
    let atlas = egui::vec2(atlas[0] as f32, atlas[1] as f32);
    let mut out = egui::Mesh::default();
    for row in &galley.rows {
        let mesh = &row.visuals.mesh;
        let glyphs = bold.map(|sections| {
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
            if let Some(glyphs) = &glyphs {
                let range = &row.visuals.glyph_vertex_range;
                let vertex = a as usize;
                if !range.contains(&vertex)
                    || !glyphs
                        .get((vertex - range.start) / 4)
                        .copied()
                        .unwrap_or_default()
                {
                    continue;
                }
            }
            let mut color = Color32::TRANSPARENT;
            let polygon = [a, b, c]
                .into_iter()
                .map(|i| {
                    let vertex = mesh.vertices[i as usize];
                    color = vertex.color;
                    Corner {
                        pos: at + vertex.pos.to_vec2(),
                        at: (vertex.uv.to_vec2() / atlas).to_pos2(),
                    }
                })
                .collect();
            let polygon = cut(polygon, mask);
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
        }
    }
    out
}

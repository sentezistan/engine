//! Text painting for `TextLabel`, `TextButton` and `TextBox`.

use super::*;

pub fn text_style(dm: &DataModel, id: InstanceId) -> (Color32, Align, Align) {
    let (color, x, y) = base_style(dm, id);
    (Tint::for_field(dm, id).apply(color), x, y)
}

fn base_style(dm: &DataModel, id: InstanceId) -> (Color32, Align, Align) {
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

fn base_placeholder(dm: &DataModel, id: InstanceId) -> Option<(String, Color32)> {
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
    let Some(Variant::String(value)) = dm.property(id, names::Text) else {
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
    let (mut tint, horizontal, vertical) = base_style(dm, id);
    let value = if value.is_empty() {
        let Some((hint, faded)) = base_placeholder(dm, id) else {
            return;
        };
        tint = faded;
        hint
    } else {
        value
    };
    let tint = group.apply(tint);
    let wrap = if wrapped {
        bounds.width()
    } else {
        f32::INFINITY
    };
    let mut job = LayoutJob::simple(value, FontId::proportional(size), tint, wrap);
    job.halign = horizontal;
    let x = along(job.halign, bounds.left(), bounds.right());

    let galley = painter.ctx().fonts(|f| f.layout_job(job));
    let height = galley.size().y;
    let y = along(vertical, bounds.top(), bounds.bottom() - height);
    let at = egui::pos2(x, y);
    if mask.is_empty() || encloses(mask, galley.mesh_bounds.translate(at.to_vec2())) {
        painter.galley(at, galley, tint);
    } else {
        painter.add(egui::Shape::mesh(cut_glyphs(
            painter.ctx(),
            &galley,
            at,
            mask,
        )));
    }
}

/// The galley as a mesh over the font atlas, each triangle cut to `mask`.
fn cut_glyphs(
    ctx: &egui::Context,
    galley: &egui::Galley,
    at: egui::Pos2,
    mask: &[egui::Pos2],
) -> egui::Mesh {
    let atlas = ctx.fonts(|f| f.font_image_size());
    let atlas = egui::vec2(atlas[0] as f32, atlas[1] as f32);
    let mut out = egui::Mesh::default();
    for row in &galley.rows {
        let mesh = &row.visuals.mesh;
        let mut indices = mesh.indices.iter().copied();
        while let (Some(a), Some(b), Some(c)) = (indices.next(), indices.next(), indices.next()) {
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

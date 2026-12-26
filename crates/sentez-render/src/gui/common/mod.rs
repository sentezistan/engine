//! Colour, alignment and outline clipping shared by GUI classes.

use super::*;

pub(super) fn color(dm: &DataModel, id: InstanceId, color: &str, transparency: &str) -> Color32 {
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

pub(super) fn alignment(
    dm: &DataModel,
    id: InstanceId,
    property: &str,
    enumeration: &str,
) -> Align {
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
pub(super) fn along(align: Align, low: f32, high: f32) -> f32 {
    match align {
        Align::Min => low,
        Align::Center => (low + high) / 2.0,
        Align::Max => high,
    }
}

/// Outline of `rect` with the given corner radii, clockwise from the top left.
pub(super) fn rounded(rect: Rect, radius: [f32; 4]) -> Vec<egui::Pos2> {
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
pub(super) struct Corner {
    pub(super) pos: egui::Pos2,
    pub(super) at: egui::Pos2,
}

/// Cuts a convex polygon by a convex clockwise outline, carrying texture coordinates along.
pub(super) fn cut(mut polygon: Vec<Corner>, outline: &[egui::Pos2]) -> Vec<Corner> {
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

pub(super) fn quad(target: Rect, source: Rect) -> Vec<Corner> {
    [
        (target.left_top(), source.left_top()),
        (target.right_top(), source.right_top()),
        (target.right_bottom(), source.right_bottom()),
        (target.left_bottom(), source.left_bottom()),
    ]
    .map(|(pos, at)| Corner { pos, at })
    .to_vec()
}

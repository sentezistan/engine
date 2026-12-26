//! Rounded outlines and convex clipping of textured polygons.

use super::*;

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

/// The part of a convex outline that lies inside another.
pub(super) fn within(shape: Vec<egui::Pos2>, outline: &[egui::Pos2]) -> Vec<egui::Pos2> {
    let polygon = shape
        .into_iter()
        .map(|pos| Corner { pos, at: pos })
        .collect();
    cut(polygon, outline).iter().map(|c| c.pos).collect()
}

/// Whether every corner of `rect` lies inside the convex clockwise outline.
pub(super) fn encloses(outline: &[egui::Pos2], rect: Rect) -> bool {
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    outline.iter().enumerate().all(|(i, &a)| {
        let edge = outline[(i + 1) % outline.len()] - a;
        corners
            .iter()
            .all(|&p| edge.x * (p.y - a.y) - edge.y * (p.x - a.x) >= 0.)
    })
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

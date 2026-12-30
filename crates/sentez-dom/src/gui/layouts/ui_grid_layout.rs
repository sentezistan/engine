//! `UIGridLayout` placement.

use super::*;

/// Cell size and columns by rows of a grid holding `count` items.
pub(in super::super) fn grid_shape(
    dm: &DataModel,
    layout: InstanceId,
    frame: Rect,
    count: usize,
) -> (Vector2, usize, usize) {
    let space = extent(frame);
    let cell = udim2(dm, layout, names::CellSize).resolve(space);
    let cell = Vector2::new(cell.x.max(0.), cell.y.max(0.));
    let cell = constrain(dm, layout, cell, space);
    let pad = udim2(dm, layout, names::CellPadding).resolve(space);
    let row = enum_name(dm, layout, names::FillDirection, "FillDirection") != Some("Vertical");
    let (room, step) = if row {
        (space.x + pad.x, cell.x + pad.x)
    } else {
        (space.y + pad.y, cell.y + pad.y)
    };
    let mut fit = if step > 0. {
        ((room + slack()) / step).floor().max(1.) as usize
    } else {
        count.max(1)
    };
    let limit = integer(dm, layout, names::FillDirectionMaxCells);
    if limit > 0 {
        fit = fit.min(limit as usize);
    }
    let along = fit.min(count);
    let lines = count.div_ceil(fit);
    if row {
        (cell, along, lines)
    } else {
        (cell, lines, along)
    }
}

pub(in super::super) fn grid(
    dm: &DataModel,
    layout: InstanceId,
    frame: Rect,
    children: &[InstanceId],
) -> Vec<(InstanceId, Rect)> {
    let items = ordered(dm, layout, children);
    let (cell, columns, rows) = grid_shape(dm, layout, frame, items.len());
    let space = extent(frame);
    let pad = udim2(dm, layout, names::CellPadding).resolve(space);
    let row = enum_name(dm, layout, names::FillDirection, "FillDirection") != Some("Vertical");
    let block = |n: usize, size: f32, gap: f32| n as f32 * size + n.saturating_sub(1) as f32 * gap;
    let origin = Vector2::new(
        frame.min.x
            + (space.x - block(columns, cell.x, pad.x))
                * fraction(
                    dm,
                    layout,
                    names::HorizontalAlignment,
                    "HorizontalAlignment",
                ),
        frame.min.y
            + (space.y - block(rows, cell.y, pad.y))
                * fraction(dm, layout, names::VerticalAlignment, "VerticalAlignment"),
    );
    let corner = match dm.property(layout, names::StartCorner) {
        Some(Variant::Enum(e)) => dm
            .db()
            .enum_info("StartCorner")
            .and_then(|i| i.by_value(e.value))
            .map(|i| i.name.as_str()),
        _ => None,
    };
    let (flip_x, flip_y) = (
        matches!(corner, Some("TopRight" | "BottomRight")),
        matches!(corner, Some("BottomLeft" | "BottomRight")),
    );
    items
        .into_iter()
        .enumerate()
        .map(|(i, id)| {
            let (mut x, mut y) = if row {
                (i % columns.max(1), i / columns.max(1))
            } else {
                (i / rows.max(1), i % rows.max(1))
            };
            if flip_x {
                x = columns - 1 - x;
            }
            if flip_y {
                y = rows - 1 - y;
            }
            let min = Vector2::new(
                origin.x + x as f32 * (cell.x + pad.x),
                origin.y + y as f32 * (cell.y + pad.y),
            );
            let size = constrain(dm, id, cell, cell);
            let origin = Vector2::new(
                min.x + (cell.x - size.x) / 2.,
                min.y + (cell.y - size.y) / 2.,
            );
            (id, rect(origin, size))
        })
        .collect()
}

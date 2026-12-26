//! `UIListLayout` (with wrapping and flex) and `UIGridLayout`.

use super::{collect, enum_name, extent, flag, integer, place, settings, udim, udim2, Placement};
use crate::DataModel;
use sentez_types::{names, InstanceId, Rect, Variant, Vector2};

/// Visible children in the order the layout places them; ties keep the tree order.
fn ordered(
    dm: &DataModel,
    parent: InstanceId,
    layout: InstanceId,
    children: &[InstanceId],
) -> Vec<InstanceId> {
    let mut items = Vec::new();
    collect(dm, parent, names::GuiObject, &mut items);
    items.retain(|id| children.contains(id));
    if enum_name(dm, layout, names::SortOrder, "SortOrder") == Some("LayoutOrder") {
        items.sort_by_key(|&id| integer(dm, id, names::LayoutOrder));
    } else {
        items.sort_by_key(|&id| dm.instance(id).map(|i| i.name().to_owned()));
    }
    items
}

/// Rounding slack that keeps sizes adding up to the frame on one line.
fn slack() -> f32 {
    settings().gui.layout_slack
}

fn fraction(dm: &DataModel, id: InstanceId, property: &str, enumeration: &str) -> f32 {
    match enum_name(dm, id, property, enumeration) {
        Some("Center") => 1. / 2.,
        Some("Right" | "Bottom") => 1.,
        _ => 0.,
    }
}

fn rect(min: Vector2, size: Vector2) -> Rect {
    Rect::new(min, Vector2::new(min.x + size.x, min.y + size.y))
}

struct Item {
    id: InstanceId,
    main: f32,
    cross: f32,
    grow: f32,
    shrink: f32,
    /// `ItemLineAlignment` of the item's `UIFlexItem`, unless it follows the layout.
    line: Option<String>,
}

fn flex_item(dm: &DataModel, id: InstanceId, fill: bool) -> (f32, f32, Option<String>) {
    let default = if fill { (1., 1.) } else { (0., 0.) };
    let Some(item) = dm.find_first_child_of_class(id, names::UIFlexItem) else {
        return (default.0, default.1, None);
    };
    let ratio = |name| {
        dm.property(item, name)
            .and_then(|v| v.as_f64())
            .unwrap_or_default()
            .max(0.) as f32
    };
    let (grow, shrink) = match enum_name(dm, item, names::FlexMode, "UIFlexMode") {
        Some("Grow") => (1., 0.),
        Some("Shrink") => (0., 1.),
        Some("Fill") => (1., 1.),
        Some("Custom") => (ratio(names::GrowRatio), ratio(names::ShrinkRatio)),
        _ => default,
    };
    let line = enum_name(dm, item, names::ItemLineAlignment, "ItemLineAlignment")
        .filter(|&n| n != "Automatic")
        .map(str::to_owned);
    (grow, shrink, line)
}

/// Start offset and extra gap that distribute `free` pixels among `count` items.
fn distribute(mode: Option<&str>, free: f32, count: usize, align: f32) -> (f32, f32) {
    let free_space = free.max(0.);
    let count_f = count as f32;
    match mode {
        Some("SpaceBetween") if count > 1 => (0., free_space / (count_f - 1.)),
        Some("SpaceAround") => (free_space / count_f / 2., free_space / count_f),
        Some("SpaceEvenly") => {
            let gap = free_space / (count_f + 1.);
            (gap, gap)
        }
        _ => (free * align, 0.),
    }
}

pub(super) fn list(
    dm: &DataModel,
    parent: InstanceId,
    layout: InstanceId,
    frame: Rect,
    children: &[InstanceId],
    preview: Option<Placement>,
) -> Vec<(InstanceId, Rect)> {
    let row = enum_name(dm, layout, names::FillDirection, "FillDirection") == Some("Horizontal");
    let space = extent(frame);
    let (space_main, space_cross) = if row {
        (space.x, space.y)
    } else {
        (space.y, space.x)
    };
    let horizontal = enum_name(dm, layout, names::HorizontalFlex, "UIFlexAlignment");
    let vertical = enum_name(dm, layout, names::VerticalFlex, "UIFlexAlignment");
    let (main_flex, cross_flex) = if row {
        (horizontal, vertical)
    } else {
        (vertical, horizontal)
    };
    let across = fraction(
        dm,
        layout,
        names::HorizontalAlignment,
        "HorizontalAlignment",
    );
    let down = fraction(dm, layout, names::VerticalAlignment, "VerticalAlignment");
    let (align_main, align_cross) = if row { (across, down) } else { (down, across) };
    let line_default = enum_name(dm, layout, names::ItemLineAlignment, "ItemLineAlignment");
    let wraps = flag(dm, layout, names::Wraps);
    let gap = udim(dm, layout, names::Padding, space_main);

    let items: Vec<Item> = ordered(dm, parent, layout, children)
        .into_iter()
        .map(|id| {
            let size = extent(place(dm, id, frame, preview));
            let (main, cross) = if row {
                (size.x, size.y)
            } else {
                (size.y, size.x)
            };
            let (grow, shrink, line) = flex_item(dm, id, main_flex == Some("Fill"));
            Item {
                id,
                main,
                cross,
                grow,
                shrink,
                line,
            }
        })
        .collect();

    let mut lines: Vec<Vec<Item>> = Vec::new();
    let mut used = 0.;
    for item in items {
        match lines.last_mut() {
            Some(line) if !wraps || used + gap + item.main <= space_main + slack() => {
                used += gap + item.main;
                line.push(item);
            }
            _ => {
                used = item.main;
                lines.push(vec![item]);
            }
        }
    }

    let mut thickness: Vec<f32> = lines
        .iter()
        .map(|l| l.iter().map(|i| i.cross).fold(0., f32::max))
        .collect();
    // A single unwrapped line spans the frame, so items align inside the whole parent.
    if !wraps {
        thickness.iter_mut().for_each(|t| *t = space_cross);
    }
    let cross_gap = udim(dm, layout, names::Padding, space_cross);
    let stacked: f32 =
        thickness.iter().sum::<f32>() + cross_gap * thickness.len().saturating_sub(1) as f32;
    if wraps && cross_flex == Some("Fill") && !thickness.is_empty() {
        let extra = (space_cross - stacked).max(0.) / thickness.len() as f32;
        thickness.iter_mut().for_each(|t| *t += extra);
    }
    let stacked: f32 =
        thickness.iter().sum::<f32>() + cross_gap * thickness.len().saturating_sub(1) as f32;
    let (mut line_at, line_extra) = if wraps {
        distribute(cross_flex, space_cross - stacked, lines.len(), align_cross)
    } else {
        (0., 0.)
    };

    let mut out = Vec::new();
    for (mut line, thick) in lines.into_iter().zip(thickness) {
        let gaps = gap * line.len().saturating_sub(1) as f32;
        let free = space_main - gaps - line.iter().map(|i| i.main).sum::<f32>();
        let grow: f32 = line.iter().map(|i| i.grow).sum();
        let shrink: f32 = line.iter().map(|i| i.shrink * i.main).sum();
        if free > 0. && grow > 0. {
            line.iter_mut()
                .for_each(|i| i.main += free * i.grow / grow.max(1.));
        } else if free < 0. && shrink > 0. {
            line.iter_mut()
                .for_each(|i| i.main = (i.main + free * i.shrink * i.main / shrink).max(0.));
        }
        let total = line.iter().map(|i| i.main).sum::<f32>() + gaps;
        let (start, extra) = distribute(main_flex, space_main - total, line.len(), align_main);
        let mut cursor = start;
        for item in line {
            let mode = item.line.as_deref().or(line_default);
            let stretch =
                mode == Some("Stretch") || (cross_flex == Some("Fill") && mode != Some("Start"));
            let size = if stretch { thick } else { item.cross };
            let within = match mode {
                Some("Start" | "Stretch") => 0.,
                Some("Center") => 1. / 2.,
                Some("End") => 1.,
                _ => align_cross,
            };
            let offset = line_at + (thick - size) * within;
            let (min, size) = if row {
                (
                    Vector2::new(frame.min.x + cursor, frame.min.y + offset),
                    Vector2::new(item.main, size),
                )
            } else {
                (
                    Vector2::new(frame.min.x + offset, frame.min.y + cursor),
                    Vector2::new(size, item.main),
                )
            };
            out.push((item.id, rect(min, size)));
            cursor += item.main + gap + extra;
        }
        line_at += thick + cross_gap + line_extra;
    }
    out
}

/// Cell size and columns by rows of a grid holding `count` items.
pub(super) fn grid_shape(
    dm: &DataModel,
    layout: InstanceId,
    frame: Rect,
    count: usize,
) -> (Vector2, usize, usize) {
    let space = extent(frame);
    let cell = udim2(dm, layout, names::CellSize).resolve(space);
    let cell = Vector2::new(cell.x.max(0.), cell.y.max(0.));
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

pub(super) fn grid(
    dm: &DataModel,
    parent: InstanceId,
    layout: InstanceId,
    frame: Rect,
    children: &[InstanceId],
) -> Vec<(InstanceId, Rect)> {
    let items = ordered(dm, parent, layout, children);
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
            (id, rect(min, cell))
        })
        .collect()
}

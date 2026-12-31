//! `UIListLayout` placement, including flex.

use super::ui_flex_item::flex_item;
use super::*;

pub(super) struct Item {
    pub(super) id: InstanceId,
    pub(super) main: f32,
    pub(super) cross: f32,
    cross_basis: f32,
    pub(super) grow: f32,
    pub(super) shrink: f32,
    /// `ItemLineAlignment` of the item's `UIFlexItem`, unless it follows the layout.
    pub(super) line: Option<String>,
}

/// Start offset and extra gap that distribute `free` pixels among `count` items.
pub(super) fn distribute(mode: Option<&str>, free: f32, count: usize, align: f32) -> (f32, f32) {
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

pub(in super::super) fn list(
    dm: &DataModel,
    layout: InstanceId,
    frame: Rect,
    children: &[InstanceId],
    sizing: &Sizing<'_>,
) -> Vec<(InstanceId, Rect)> {
    let row = list_horizontal(dm, layout);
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

    let items: Vec<Item> = ordered(dm, layout, children)
        .into_iter()
        .map(|id| {
            let size = extent(place(dm, id, frame, sizing));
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
                cross_basis: cross,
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
        for item in &mut line {
            let mode = item.line.as_deref().or(line_default);
            let stretch =
                mode == Some("Stretch") || (cross_flex == Some("Fill") && mode != Some("Start"));
            let cross = if stretch { thick } else { item.cross };
            let requested = if row {
                Vector2::new(item.main, cross)
            } else {
                Vector2::new(cross, item.main)
            };
            let actual = constrain(dm, item.id, requested, space);
            (item.main, item.cross) = if row {
                (actual.x, actual.y)
            } else {
                (actual.y, actual.x)
            };
        }
        fit_line(dm, &mut line, row, space, space_main - gaps);
        let total = line.iter().map(|i| i.main).sum::<f32>() + gaps;
        let (start, extra) = distribute(main_flex, space_main - total, line.len(), align_main);
        let mut cursor = start;
        for item in line {
            let mode = item.line.as_deref().or(line_default);
            let size = item.cross;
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

/// Freeze constrained items and redistribute their unused share from the original bases.
fn fit_line(dm: &DataModel, line: &mut [Item], row: bool, space: Vector2, available: f32) {
    let mut free = available - line.iter().map(|i| i.main).sum::<f32>();
    if free == 0. {
        return;
    }
    let growing = free > 0.;
    for item in line.iter_mut() {
        item.cross_basis = item.cross;
    }
    let weight = |item: &Item| {
        if growing {
            item.grow
        } else {
            item.shrink * item.main
        }
    };
    loop {
        let total: f32 = line.iter().map(weight).sum();
        if total <= 0. || !total.is_finite() || !free.is_finite() {
            return;
        }
        let share = free / if growing { total.max(1.) } else { total };
        let mut limited = false;
        for item in line.iter_mut() {
            let w = weight(item);
            if w <= 0. {
                continue;
            }
            let target = item.main + share * w;
            let request = if row {
                Vector2::new(target.max(0.), item.cross_basis)
            } else {
                Vector2::new(item.cross_basis, target.max(0.))
            };
            let actual = constrain(dm, item.id, request, space);
            let main = if row { actual.x } else { actual.y };
            item.cross = if row { actual.y } else { actual.x };
            if main != target {
                free -= main - item.main;
                item.main = main;
                item.grow = 0.;
                item.shrink = 0.;
                limited = true;
            }
        }
        if !limited {
            for item in line.iter_mut() {
                item.main += share * weight(item);
            }
            return;
        }
    }
}

pub fn list_horizontal(dm: &DataModel, layout: InstanceId) -> bool {
    enum_name(dm, layout, names::FillDirection, "FillDirection") == Some("Horizontal")
}

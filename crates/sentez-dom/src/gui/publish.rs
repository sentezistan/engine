//! Writes the read-only `Absolute*` properties back to the model.

use super::*;

/// Writes `AbsolutePosition`, `AbsoluteSize` and `AbsoluteContentSize` from a finished layout.
/// Only changed values are written, so property signals fire on real changes.
pub fn publish(dm: &mut DataModel, screens: &[InstanceId], elements: &[Element], size: Vector2) {
    let _ = elements;
    layout_and_publish(dm, screens, size);
}

/// Compute visible elements and publish geometry for hidden descendants in the same walk.
pub fn layout_and_publish(
    dm: &mut DataModel,
    screens: &[InstanceId],
    size: Vector2,
) -> Vec<Element> {
    layout_with_metrics(dm, screens, size, None)
}

/// Publish geometry and optional font metrics for visible and hidden objects.
pub fn layout_with_metrics(
    dm: &mut DataModel,
    screens: &[InstanceId],
    size: Vector2,
    text: Option<&dyn TextMetrics>,
) -> Vec<Element> {
    let sizing = Sizing {
        text,
        ..Default::default()
    };
    let viewport = Rect::new(Vector2::ZERO, size);
    let mut geometry = Geometry::default();
    let elements = walk_screens(dm, screens, size, &sizing, Some(&mut geometry));
    let mut by_screen = std::collections::HashMap::new();
    let mut bounds_by_parent = std::collections::HashMap::new();
    let mut writes = Vec::new();
    for (id, canvas, window) in geometry.scrolls {
        writes.push((id, names::AbsoluteCanvasSize, canvas));
        writes.push((id, names::AbsoluteWindowSize, window));
    }
    for (root, id, rect) in geometry.rects {
        if let Some(metrics) = text {
            metrics.publish(dm, id, extent(rect));
        }
        by_screen
            .entry(root)
            .or_insert_with(Vec::new)
            .push((id, rect));
        if let Some(parent) = dm.parent(id).filter(|_| flag(dm, id, names::Visible)) {
            bounds_by_parent
                .entry(parent)
                .and_modify(|r: &mut Rect| {
                    r.min.x = r.min.x.min(rect.min.x);
                    r.min.y = r.min.y.min(rect.min.y);
                    r.max.x = r.max.x.max(rect.max.x);
                    r.max.y = r.max.y.max(rect.max.y);
                })
                .or_insert(rect);
        }
    }
    for &gui in screens {
        let frame = screen_frame(dm, gui, viewport);
        // Positions are reported from below the top bar once a screen states how it treats it.
        let origin = match dm
            .instance(gui)
            .and_then(|i| i.props.get(names::IgnoreGuiInset))
        {
            Some(_) => settings().gui.top_inset,
            None => 0.,
        };
        let children = by_screen.remove(&gui).unwrap_or_default();
        for (id, rect) in std::iter::once((gui, frame)).chain(children) {
            let at = Vector2::new(rect.min.x, rect.min.y - origin);
            writes.push((id, names::AbsolutePosition, at));
            writes.push((id, names::AbsoluteSize, extent(rect)));
            let layout = dm
                .find_first_child_of_class(id, names::UIListLayout)
                .or_else(|| dm.find_first_child_of_class(id, names::UIGridLayout));
            if let Some(layout) = layout {
                let bounds = bounds_by_parent.get(&id).copied();
                writes.push((
                    layout,
                    names::AbsoluteContentSize,
                    bounds.map_or(Vector2::ZERO, extent),
                ));
                if dm.is_a(layout, names::UIGridLayout) {
                    let count = dm
                        .children(id)
                        .iter()
                        .filter(|&&c| dm.is_a(c, names::GuiObject) && flag(dm, c, names::Visible))
                        .count();
                    let frame = padded(dm, id, rect);
                    let (cell, columns, rows) = layouts::grid_shape(dm, layout, frame, count);
                    writes.push((layout, names::AbsoluteCellSize, cell));
                    let shape = Vector2::new(columns as f32, rows as f32);
                    writes.push((layout, names::AbsoluteCellCount, shape));
                }
            }
        }
    }
    for (id, name, value) in writes {
        let value = Variant::Vector2(value);
        if dm.property(id, name).as_ref() != Some(&value) {
            // Every target is a GuiBase2d or layout, which declare these members.
            let _ = dm.set_runtime_property(id, name, value);
        }
    }
    elements
}

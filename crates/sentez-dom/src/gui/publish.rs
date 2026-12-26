//! Writes the read-only `Absolute*` properties back to the model.

use super::*;

/// Writes `AbsolutePosition`, `AbsoluteSize` and `AbsoluteContentSize` from a finished layout.
/// Only changed values are written, so property signals fire on real changes.
pub fn publish(dm: &mut DataModel, screens: &[InstanceId], elements: &[Element], size: Vector2) {
    let viewport = Rect::new(Vector2::ZERO, size);
    // Invisible objects report geometry too, so they need their own pass.
    let all = walk_screens(dm, screens, size, None, true);
    let elements = if all.len() > elements.len() {
        &all
    } else {
        elements
    };
    let mut writes = Vec::new();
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
        let mut owned = vec![(gui, frame)];
        owned.extend(
            elements
                .iter()
                .filter(|e| dm.is_descendant_of(e.id, gui))
                .map(|e| (e.id, e.rect)),
        );
        for &(id, rect) in &owned {
            let at = Vector2::new(rect.min.x, rect.min.y - origin);
            writes.push((id, names::AbsolutePosition, at));
            writes.push((id, names::AbsoluteSize, extent(rect)));
            let layout = dm
                .find_first_child_of_class(id, names::UIListLayout)
                .or_else(|| dm.find_first_child_of_class(id, names::UIGridLayout));
            if let Some(layout) = layout {
                let bounds = owned
                    .iter()
                    .filter(|(child, _)| {
                        dm.parent(*child) == Some(id) && flag(dm, *child, names::Visible)
                    })
                    .map(|(_, r)| *r)
                    .reduce(|a, b| {
                        Rect::new(
                            Vector2::new(a.min.x.min(b.min.x), a.min.y.min(b.min.y)),
                            Vector2::new(a.max.x.max(b.max.x), a.max.y.max(b.max.y)),
                        )
                    });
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
}

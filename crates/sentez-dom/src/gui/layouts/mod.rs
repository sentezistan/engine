//! `UIListLayout` (with wrapping and flex) and `UIGridLayout`.

use super::{collect, enum_name, extent, flag, integer, place, settings, udim, udim2, Placement};
use crate::DataModel;
use sentez_types::{names, InstanceId, Rect, Variant, Vector2};
mod ui_flex_item;
mod ui_list_layout;
pub(super) use ui_list_layout::list;
pub use ui_list_layout::list_horizontal;
mod ui_grid_layout;
pub(super) use ui_grid_layout::{grid, grid_shape};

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

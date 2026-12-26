//! `UICorner`: per-corner radii.

use super::*;

pub(super) fn corners(dm: &DataModel, id: InstanceId, rect: Rect) -> [f32; 4] {
    let Some(corner) = dm.find_first_child_of_class(id, names::UICorner) else {
        return [0.; 4];
    };
    let size = extent(rect);
    let short = size.x.min(size.y);
    let written = |name: &str| {
        dm.instance(corner)
            .is_some_and(|i| i.props.contains_key(name))
    };
    [
        names::TopLeftRadius,
        names::TopRightRadius,
        names::BottomRightRadius,
        names::BottomLeftRadius,
    ]
    .map(|name| {
        // Files from before per-corner radii carry only `CornerRadius`.
        let from = if !written(name) && written(names::CornerRadius) {
            names::CornerRadius
        } else {
            name
        };
        udim(dm, corner, from, short).min(short / 2.).max(0.)
    })
}

//! Intrinsic measurement is local to one layout walk. Never feed last frame's absolute size back.
use super::*;
use std::{cell::RefCell, collections::HashMap};

/// Font-dependent work supplied by the host, keeping the DOM renderer-independent.
pub trait TextMetrics {
    fn intrinsic(
        &self,
        dm: &DataModel,
        id: InstanceId,
        available: Vector2,
        auto_x: bool,
    ) -> Vector2;
    fn publish(&self, dm: &mut DataModel, id: InstanceId, size: Vector2);
}

#[derive(Default)]
pub(super) struct Sizing<'a> {
    pub preview: &'a [Placement],
    pub text: Option<&'a dyn TextMetrics>,
    pub content: RefCell<HashMap<InstanceId, (Vector2, Vector2)>>,
}

impl Sizing<'_> {
    pub fn resolve(&self, dm: &DataModel, id: InstanceId, base: Vector2) -> Vector2 {
        let (x, y) = match enum_name(dm, id, names::AutomaticSize, names::AutomaticSize) {
            Some("X") => (true, false),
            Some("Y") => (false, true),
            Some("XY") => (true, true),
            _ => return base,
        };
        // A dry scroll pass and final placement can have different wrapping widths.
        let cached = self
            .content
            .borrow()
            .get(&id)
            .copied()
            .filter(|(basis, _)| *basis == base)
            .map(|(_, size)| size);
        let required = cached.unwrap_or_else(|| {
            let frame = Rect::new(Vector2::ZERO, base);
            let inside = padded(dm, id, frame);
            let mut needed = self.text.map_or(Vector2::ZERO, |text| {
                text.intrinsic(dm, id, extent(inside), x)
            });
            let mut children = Vec::new();
            collect(dm, id, names::GuiObject, &mut children);
            children.retain(|&child| flag(dm, child, names::Visible));
            let items = arranged(dm, id, inside, &children, self);
            if items.is_empty() {
                for child in children {
                    let r = place(dm, child, inside, self);
                    needed.x = needed.x.max(r.max.x - inside.min.x);
                    needed.y = needed.y.max(r.max.y - inside.min.y);
                }
            } else {
                // Alignment may put a centred list at a negative origin during measurement.
                let mut bounds = items[0].1;
                for (_, r) in items {
                    bounds.min.x = bounds.min.x.min(r.min.x);
                    bounds.min.y = bounds.min.y.min(r.min.y);
                    bounds.max.x = bounds.max.x.max(r.max.x);
                    bounds.max.y = bounds.max.y.max(r.max.y);
                }
                needed.x = needed.x.max(extent(bounds).x);
                needed.y = needed.y.max(extent(bounds).y);
            }
            if let Some(pad) = dm.find_first_child_of_class(id, names::UIPadding) {
                let grow = |content: f32, initial: f32, sides: [&str; 2]| {
                    let mut fixed = content;
                    let mut fraction = 0.;
                    for side in sides {
                        if let Some(Variant::UDim(value)) = dm.property(pad, side) {
                            fixed += value.offset as f32;
                            fraction += value.scale;
                        }
                    }
                    // Padding depends on the final extent. At 100% no finite fit exists.
                    if fraction < 1. {
                        fixed / (1. - fraction)
                    } else {
                        fixed + initial * fraction
                    }
                };
                if x {
                    needed.x = grow(needed.x, base.x, [names::PaddingLeft, names::PaddingRight]);
                }
                if y {
                    needed.y = grow(needed.y, base.y, [names::PaddingTop, names::PaddingBottom]);
                }
            }
            self.content.borrow_mut().insert(id, (base, needed));
            needed
        });
        Vector2::new(
            if x { base.x.max(required.x) } else { base.x },
            if y { base.y.max(required.y) } else { base.y },
        )
    }
}

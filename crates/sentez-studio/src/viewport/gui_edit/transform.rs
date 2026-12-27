use super::{viewport_metrics, Drag, EditorSession, Element, Placement, Tool};
use egui::{Context, Key, Modifiers, Pos2, Vec2};
use sentez_dom::DataModel;
use sentez_types::{names, InstanceId, UDim, Variant};

pub(super) fn parent_size(dm: &DataModel, id: InstanceId) -> Option<Vec2> {
    let parent = dm.parent(id)?;
    let Variant::Vector2(v) = dm.property(parent, names::AbsoluteSize)? else {
        return None;
    };
    Some(egui::vec2(v.x, v.y))
}

fn adjust(value: &mut UDim, delta: f32, parent: f32) {
    if delta == 0. {
        return;
    }
    let m = viewport_metrics();
    if value.offset == 0
        && value.scale.abs() > m.gui_scale_epsilon
        && parent.abs() > m.gui_parent_epsilon
    {
        value.scale = ((value.scale + delta / parent) * m.gui_scale_precision).round()
            / m.gui_scale_precision;
    } else {
        value.offset = value.offset.saturating_add(delta.round() as i32);
    }
}

impl Drag {
    pub(super) fn placement(&self, p: Pos2, mods: Modifiers) -> Placement {
        let mut next = self.start;
        let delta = p - self.origin;
        let symmetric = mods.ctrl || mods.command;
        let mut shift = delta;
        if self.edge != Vec2::ZERO {
            let min = Vec2::splat(viewport_metrics().gui_min_size);
            let mut growth = delta * self.edge * if symmetric { 2. } else { 1. };
            if mods.shift && self.edge.x != 0. && self.edge.y != 0. {
                let extent = self.extent.max(min);
                let fraction = growth / extent;
                growth = extent
                    * if fraction.x.abs() >= fraction.y.abs() {
                        fraction.x
                    } else {
                        fraction.y
                    };
            }
            growth = growth.max(min - self.extent);
            adjust(&mut next.size.x, growth.x, self.parent.x);
            adjust(&mut next.size.y, growth.y, self.parent.y);
            let correction = |before: UDim, after: UDim, parent: f32, edge: f32, anchor: f32| {
                if symmetric || edge == 0. {
                    return 0.;
                }
                let applied = after.resolve(parent) - before.resolve(parent);
                applied * if edge < 0. { anchor - 1. } else { anchor }
            };
            shift = egui::vec2(
                correction(
                    self.start.size.x,
                    next.size.x,
                    self.parent.x,
                    self.edge.x,
                    self.anchor.x,
                ),
                correction(
                    self.start.size.y,
                    next.size.y,
                    self.parent.y,
                    self.edge.y,
                    self.anchor.y,
                ),
            );
        }
        adjust(&mut next.position.x, shift.x, self.parent.x);
        adjust(&mut next.position.y, shift.y, self.parent.y);
        next
    }
}

pub(super) fn nudge(ctx: &Context, s: &mut EditorSession, elements: &[Element]) {
    let mut targets = Vec::new();
    if s.selection.is_empty()
        || !ctx.input(|i| {
            [
                Key::ArrowLeft,
                Key::ArrowRight,
                Key::ArrowUp,
                Key::ArrowDown,
            ]
            .iter()
            .any(|k| i.key_pressed(*k))
        })
    {
        return;
    }
    {
        let dm = s.dm.borrow();
        for &id in &s.selection {
            if !elements.iter().any(|e| e.id == id) {
                continue;
            }
            let Some(parent) = dm.parent(id) else {
                continue;
            };
            if [names::UIListLayout, names::UIGridLayout]
                .iter()
                .any(|class| dm.find_first_child_of_class(parent, class).is_some())
            {
                continue;
            }
            if let (Some(size), Some(Variant::UDim2(pos))) =
                (parent_size(&dm, id), dm.property(id, names::Position))
            {
                targets.push((id, size, pos));
            }
        }
    }
    if targets.is_empty() {
        return;
    }
    let delta = ctx.input_mut(|i| {
        let mods = i.modifiers;
        if mods.alt || mods.command || mods.ctrl {
            return Vec2::ZERO;
        }
        let step = if mods.shift {
            viewport_metrics().gui_fast_nudge
        } else {
            viewport_metrics().gui_nudge
        };
        let mut tap = |key| if i.consume_key(mods, key) { step } else { 0. };
        egui::vec2(
            tap(Key::ArrowRight) - tap(Key::ArrowLeft),
            tap(Key::ArrowDown) - tap(Key::ArrowUp),
        )
    });
    if delta != Vec2::ZERO {
        s.edit(Tool::Move.undo_label(), None, |dm| {
            for (id, size, mut pos) in targets {
                adjust(&mut pos.x, delta.x, size.x);
                adjust(&mut pos.y, delta.y, size.y);
                let _ = dm.set_property(id, names::Position, Variant::UDim2(pos));
            }
        });
    }
}

#[test]
fn preserves_scale_only_and_mixed_units() {
    let mut scale = UDim::new(0.25, 0);
    adjust(&mut scale, 10., 300.);
    assert_eq!(scale, UDim::new(0.2833, 0));
    let mut mixed = UDim::new(0.25, 2);
    adjust(&mut mixed, -12., 300.);
    assert_eq!(mixed, UDim::new(0.25, -10));
}

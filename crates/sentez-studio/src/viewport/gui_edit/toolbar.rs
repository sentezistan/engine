use super::{
    names, screen, viewport_metrics, EditorSession, Element, Overlay, Rect, Variant, Vector2,
};
use crate::config::GuiAction;
use egui::{Ui, Vec2};
use sentez_dom::DataModel;
use sentez_types::{UDim, UDim2};

fn convert(dm: &mut DataModel, element: &Element) {
    let id = element.id;
    let (parent, basis) = super::transform::bases(dm, element);
    let (Some(Variant::UDim2(mut pos)), Some(Variant::UDim2(mut size))) = (
        dm.property(id, names::Position),
        dm.property(id, names::Size),
    ) else {
        return;
    };
    let scale = [pos.x, pos.y, size.x, size.y].iter().any(|v| v.offset != 0);
    let precision = viewport_metrics().gui_bar.precision;
    for (v, parent) in [(&mut pos, parent), (&mut size, basis)] {
        let parent = parent.max(Vec2::splat(1.));
        for (dim, length) in [(&mut v.x, parent.x), (&mut v.y, parent.y)] {
            *dim = if scale {
                UDim::new(
                    ((dim.scale + dim.offset as f32 / length) * precision).round() / precision,
                    0,
                )
            } else {
                UDim::new(0., dim.resolve(length).round() as i32)
            };
        }
    }
    let _ = dm.set_property(id, names::Position, Variant::UDim2(pos));
    let _ = dm.set_property(id, names::Size, Variant::UDim2(size));
}

fn apply(s: &mut EditorSession, action: GuiAction, label: &str, elements: &[Element]) {
    use GuiAction::*;
    match action {
        Duplicate => return s.duplicate_selection(),
        Delete => return s.delete_selection(),
        _ => {}
    }
    let ids = s.selection.clone();
    s.edit(label, None, |dm| {
        for id in ids {
            match action {
                Convert => {
                    if let Some(element) = elements.iter().find(|e| e.id == id) {
                        convert(dm, element);
                    }
                }
                Center | Fill => {
                    let pivot = if action == Center { 1. / 2. } else { 0. };
                    let _ = dm.set_property(
                        id,
                        names::AnchorPoint,
                        Variant::Vector2(Vector2::new(pivot, pivot)),
                    );
                    let _ = dm.set_property(
                        id,
                        names::Position,
                        Variant::UDim2(UDim2::new(pivot, 0, pivot, 0)),
                    );
                    if action == Fill {
                        let _ = dm.set_property(
                            id,
                            names::Size,
                            Variant::UDim2(UDim2::new(1., 0, 1., 0)),
                        );
                    }
                }
                Forward | Backward => {
                    let value = match dm.property(id, names::ZIndex) {
                        Some(Variant::Int(z)) => z as i32,
                        _ => 1,
                    };
                    let next = value.saturating_add(if action == Forward { 1 } else { -1 });
                    let _ = dm.set_property(id, names::ZIndex, Variant::Int(i64::from(next)));
                }
                Duplicate | Delete => unreachable!(),
            }
        }
    });
}

impl super::Editor {
    pub(in super::super) fn toolbar(
        &self,
        ui: &Ui,
        s: &mut EditorSession,
        rect: Rect,
        out: &Overlay,
    ) {
        if self.drag.is_some()
            || self.group.is_some()
            || self.reorder.is_some()
            || s.gui_text.is_some()
            || out.editing.is_some()
            || s.tool == super::Tool::None
        {
            return;
        }
        let Some(e) = out.bounds(s) else { return };
        if !s
            .selection
            .iter()
            .all(|id| out.elements.iter().any(|item| item.id == *id))
        {
            return;
        }
        let bounds = screen(e.rect, rect.min);
        if !bounds.intersects(rect) {
            return;
        }
        if let Some(i) = crate::ui::widgets::gui_toolbar(ui, rect, bounds) {
            let item = &viewport_metrics().gui_bar.buttons[i];
            apply(s, item.action, &item.label, &out.elements);
        }
    }
}

#[test]
fn quick_actions_preserve_geometry_and_undo() {
    let (mut s, id) = super::tests::fixture();
    s.select(id, false);
    let elements = super::cache::LayoutCache::default().layout(&s, Vector2::new(400., 300.));
    let bar = &viewport_metrics().gui_bar;
    assert!(bar.buttons.iter().all(|b| crate::ui::icons::has(&b.icon)));
    let run = |s: &mut EditorSession, action| {
        apply(
            s,
            action,
            &bar.buttons
                .iter()
                .find(|b| b.action == action)
                .unwrap()
                .label,
            &elements,
        )
    };
    run(&mut s, GuiAction::Convert);
    assert_eq!(
        s.dm.borrow().property(id, names::Size),
        Some(Variant::UDim2(UDim2::new(0.25, 0, 0.2, 0)))
    );
    run(&mut s, GuiAction::Convert);
    assert_eq!(
        s.dm.borrow().property(id, names::Size),
        Some(Variant::UDim2(UDim2::new(0., 100, 0., 60)))
    );
    run(&mut s, GuiAction::Fill);
    assert_eq!(
        s.dm.borrow().property(id, names::AnchorPoint),
        Some(Variant::Vector2(Vector2::ZERO))
    );
    s.undo();
    assert_eq!(
        s.dm.borrow().property(id, names::AnchorPoint),
        Some(Variant::Vector2(Vector2::new(0.5, 0.5)))
    );
}

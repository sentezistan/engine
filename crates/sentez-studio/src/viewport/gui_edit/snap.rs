use super::{screen, viewport_metrics, EditorSession, Element, Pos2, Rect, Vec2};
use egui::Modifiers;

pub(super) struct Targets {
    start: Rect,
    pub(super) parent: Option<Rect>,
    boxes: Vec<Rect>,
}

impl Targets {
    pub(super) fn collect(
        s: &EditorSession,
        e: &Element,
        items: &[Element],
        viewport: Rect,
    ) -> Self {
        let origin = viewport.min;
        let dm = s.dm.borrow();
        let mut container_bounds = None;
        let mut boxes = Vec::new();
        if let Some(parent) = dm.parent(e.id) {
            if let Some(container) = items.iter().find(|item| item.id == parent) {
                boxes.push(screen(
                    sentez_dom::gui::padded(&dm, parent, container.rect),
                    origin,
                ));
            } else if dm.is_a(parent, sentez_types::names::ScreenGui) {
                let bounds = sentez_types::Rect::new(
                    sentez_types::Vector2::ZERO,
                    sentez_types::Vector2::new(viewport.width(), viewport.height()),
                );
                // Root rulers measure the visible canvas, even when layout reserves the top bar.
                boxes.push(viewport);
                let frame = sentez_dom::gui::screen_frame(&dm, parent, bounds);
                let content = screen(sentez_dom::gui::padded(&dm, parent, frame), origin);
                if content != viewport {
                    boxes.push(content);
                }
            }
            container_bounds = boxes.first().copied();
            boxes.extend(
                items
                    .iter()
                    .filter(|item| item.id != e.id && dm.parent(item.id) == Some(parent))
                    .map(|item| screen(item.rect, origin))
                    .filter(|r| r.is_positive()),
            );
        }
        Self {
            parent: container_bounds,
            start: screen(e.rect, origin),
            boxes,
        }
    }

    pub(super) fn align(
        &self,
        delta: Vec2,
        edge: Vec2,
        mods: Modifiers,
        guides: &mut Vec<[Pos2; 2]>,
    ) -> Vec2 {
        let moving = edge == Vec2::ZERO;
        if mods.shift || (!moving && (mods.ctrl || mods.command)) {
            return delta;
        }
        let mut bounds = self.start;
        let mut correction = Vec2::ZERO;
        for axis in 0..2 {
            if !moving && edge[axis] == 0. {
                continue;
            }
            if moving || edge[axis] < 0. {
                bounds.min[axis] += delta[axis];
            }
            if moving || edge[axis] > 0. {
                bounds.max[axis] += delta[axis];
            }
        }
        for axis in 0..2 {
            if !moving && edge[axis] == 0. {
                continue;
            }
            let mut best = None;
            let mut limit = viewport_metrics().gui_snap_distance;
            for (side, point) in [(-1., bounds.min), (0., bounds.center()), (1., bounds.max)] {
                if !moving && side != edge[axis] {
                    continue;
                }
                for target in &self.boxes {
                    for at in [target.min, target.center(), target.max] {
                        let shift = at[axis] - point[axis];
                        if shift.abs() < limit || (best.is_none() && shift.abs() <= limit) {
                            limit = shift.abs();
                            best = Some((shift, at[axis], *target));
                        }
                    }
                }
            }
            if let Some((shift, coord, target)) = best {
                correction[axis] = shift;
                let mut line = bounds.union(target);
                line.min[axis] = coord;
                line.max[axis] = coord;
                guides.push([line.min, line.max]);
            }
        }
        delta + correction
    }
}

#[test]
fn aligns_edges_and_centers_but_respects_modifiers() {
    let targets = Targets {
        parent: None,
        start: Rect::from_min_size(Pos2::ZERO, Vec2::splat(20.)),
        boxes: vec![Rect::from_min_size(egui::pos2(40., 40.), Vec2::splat(30.))],
    };
    let mut guides = Vec::new();
    let delta = egui::vec2(16., 45.);
    assert_eq!(
        targets.align(delta, Vec2::ZERO, Modifiers::NONE, &mut guides),
        egui::vec2(20., 45.)
    );
    assert_eq!(guides.len(), 2);
    guides.clear();
    assert_eq!(
        targets.align(delta, Vec2::ZERO, Modifiers::SHIFT, &mut guides),
        delta
    );
    assert_eq!(
        targets.align(delta, egui::vec2(1., 0.), Modifiers::CTRL, &mut guides),
        delta
    );
    assert!(guides.is_empty());
}

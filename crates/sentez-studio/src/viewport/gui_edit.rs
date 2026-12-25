use crate::{
    config::viewport_metrics,
    session::{EditorSession, Tool},
    ui::rgb,
};
use egui::{CursorIcon, Painter, Pos2, Rect, Response, Stroke, Vec2};
use sentez_dom::gui::{self, Element, Placement};
use sentez_types::{names, Variant, Vector2};

#[derive(Default)]
pub(super) struct Editor {
    drag: Option<Drag>,
}
struct Drag {
    epoch: u64,
    start: Placement,
    anchor: Vector2,
    extent: Vec2,
    origin: Pos2,
    edge: Vec2,
}
#[derive(Default)]
pub(super) struct Overlay {
    elements: Vec<Element>,
    pub consumed: bool,
    pub hover: bool,
}
fn screen(r: sentez_types::Rect, origin: Pos2) -> Rect {
    Rect::from_min_max(
        origin + egui::vec2(r.min.x, r.min.y),
        origin + egui::vec2(r.max.x, r.max.y),
    )
}
fn handles(e: Element, origin: Pos2) -> impl Iterator<Item = (Pos2, Vec2)> {
    let rect = screen(e.rect, origin);
    let clip = screen(e.clip, origin);
    [-1., 0., 1.]
        .into_iter()
        .flat_map(move |x| [-1., 0., 1.].into_iter().map(move |y| egui::vec2(x, y)))
        .filter(|&d| d != Vec2::ZERO)
        .map(move |d| (rect.center() + d * rect.size() / 2., d))
        .filter(move |(p, _)| clip.contains(*p))
}
impl Drag {
    fn begin(s: &EditorSession, e: Element, origin: Pos2, edge: Vec2) -> Option<Self> {
        let id = e.id;
        let dm = s.dm.borrow();
        let Some(Variant::UDim2(position)) = dm.property(id, names::Position) else {
            return None;
        };
        let Some(Variant::UDim2(size)) = dm.property(id, names::Size) else {
            return None;
        };
        let anchor = match dm.property(id, names::AnchorPoint) {
            Some(Variant::Vector2(v)) => v,
            _ => Vector2::ZERO,
        };
        Some(Self {
            epoch: s.documents.epoch,
            start: Placement { id, position, size },
            anchor,
            extent: screen(e.rect, Pos2::ZERO).size(),
            origin,
            edge,
        })
    }
    fn placement(&self, p: Pos2) -> Placement {
        let delta = (p - self.origin).round();
        let mut out = self.start;
        let axis = |pos: &mut i32, size: &mut i32, edge: f32, extent: f32, anchor: f32, d: f32| {
            if self.edge == Vec2::ZERO {
                *pos = pos.saturating_add(d as i32);
            } else if edge != 0. && d != 0. {
                let change =
                    (edge * d).max((viewport_metrics().gui_min_size - extent).ceil()) as i32;
                *size = size.saturating_add(change);
                let factor = if edge < 0. { anchor - 1. } else { anchor };
                *pos = pos.saturating_add((factor * change as f32).round() as i32);
            }
        };
        axis(
            &mut out.position.x.offset,
            &mut out.size.x.offset,
            self.edge.x,
            self.extent.x,
            self.anchor.x,
            delta.x,
        );
        axis(
            &mut out.position.y.offset,
            &mut out.size.y.offset,
            self.edge.y,
            self.extent.y,
            self.anchor.y,
            delta.y,
        );
        out
    }
    fn commit(&self, s: &mut EditorSession, next: Placement) {
        if self.start.position == next.position && self.start.size == next.size {
            return;
        }
        let tool = if self.edge == Vec2::ZERO {
            Tool::Move
        } else {
            Tool::Scale
        };
        s.edit(tool.undo_label(), None, |dm| {
            if self.start.position != next.position {
                let _ = dm.set_property(next.id, names::Position, Variant::UDim2(next.position));
            }
            if self.start.size != next.size {
                let _ = dm.set_property(next.id, names::Size, Variant::UDim2(next.size));
            }
        });
    }
}
impl Overlay {
    fn selected(&self, s: &EditorSession) -> Option<Element> {
        let id = s.primary()?;
        self.elements.iter().copied().find(|e| e.id == id)
    }
    pub fn paint(&self, painter: &Painter, rect: Rect, s: &EditorSession) {
        sentez_render::gui::paint_elements(painter, rect, &s.dm.borrow(), &self.elements);
        if let Some(e) = self.selected(s) {
            let st = &sentez_render::style().selection;
            let stroke = Stroke::new(st.outline_width, rgb(st.outline));
            let clipped = painter.with_clip_rect(screen(e.clip, rect.min));
            clipped.rect_stroke(screen(e.rect, rect.min), 0., stroke);
            for (p, _) in handles(e, rect.min) {
                painter.circle(
                    p,
                    viewport_metrics().gui_handle_radius,
                    rgb(crate::config::gizmo().colors.pivot_dot),
                    stroke,
                );
            }
        }
    }
}
impl Editor {
    pub fn update(&mut self, resp: &Response, s: &mut EditorSession) -> Overlay {
        let mut out = Overlay::default();
        if s.is_playing() {
            self.drag = None;
            return out;
        }
        let rect = resp.rect;
        let size = Vector2::new(rect.width(), rect.height());
        let roots = gui::screens(&s.dm.borrow(), false);
        {
            let dm = s.dm.borrow();
            out.elements = gui::layout(&dm, &roots, size);
            out.elements.retain(|e| {
                [names::Frame, names::TextLabel, names::TextButton]
                    .iter()
                    .any(|class| dm.is_a(e.id, class))
            });
        }
        let ctx = &resp.ctx;
        let (pos, pressed, released, down, cancel) = ctx.input(|i| {
            let p = &i.pointer;
            (
                p.interact_pos(),
                p.primary_pressed(),
                p.primary_released(),
                p.primary_down(),
                !i.focused
                    || i.key_pressed(egui::Key::Escape)
                    || p.secondary_down()
                    || p.middle_down(),
            )
        });
        out.consumed = self.drag.is_some();
        if cancel
            || (!down && !released)
            || self.drag.as_ref().is_some_and(|d| {
                d.epoch != s.documents.epoch || out.selected(s).map(|e| e.id) != Some(d.start.id)
            })
        {
            self.drag = None;
        }
        let Some(p) = pos else { return out };
        if !cancel && (resp.hovered() || resp.is_pointer_button_down_on() || resp.clicked()) {
            let grip = out.selected(s).and_then(|e| {
                handles(e, rect.min)
                    .find(|(a, _)| a.distance(p) <= viewport_metrics().gui_hit_radius)
                    .map(|(_, d)| (e, d))
            });
            let local = p - rect.min;
            let hit = grip.or_else(|| {
                let id = gui::hit(&out.elements, Vector2::new(local.x, local.y))?;
                out.elements
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| (*e, Vec2::ZERO))
            });
            if let Some((e, edge)) = hit {
                out.hover = true;
                ctx.set_cursor_icon(match (edge.x, edge.y) {
                    (0., 0.) => CursorIcon::Move,
                    (_, 0.) => CursorIcon::ResizeHorizontal,
                    (0., _) => CursorIcon::ResizeVertical,
                    (x, y) if x == y => CursorIcon::ResizeNwSe,
                    _ => CursorIcon::ResizeNeSw,
                });
                if pressed {
                    s.select(e.id, false);
                    self.drag = Drag::begin(s, e, p, edge);
                    out.consumed = true;
                }
            }
        }
        if let Some(d) = &self.drag {
            out.consumed = true;
            let next = d.placement(p);
            out.elements = gui::layout_preview(&s.dm.borrow(), &roots, size, Some(next));
            if released {
                d.commit(s, next);
                self.drag = None;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{pos2, Context, Event, RawInput};
    use sentez_types::{InstanceId, UDim2};

    #[derive(Default)]
    struct Harness {
        editor: Editor,
        ctx: Context,
    }
    impl Harness {
        fn frame(
            &mut self,
            s: &mut EditorSession,
            p: Pos2,
            press: Option<bool>,
            escape: bool,
        ) -> Overlay {
            let mut events = vec![Event::PointerMoved(p)];
            if let Some(pressed) = press {
                events.push(Event::PointerButton {
                    pos: p,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                });
            }
            if escape {
                events.push(Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default(),
                });
            }
            let raw = RawInput {
                events,
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 300.))),
                ..Default::default()
            };
            let mut overlay = Overlay::default();
            let _ = self.ctx.run(raw, |ctx| {
                egui::CentralPanel::default()
                    .frame(egui::Frame::none())
                    .show(ctx, |ui| {
                        let (resp, painter) =
                            ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                        overlay = self.editor.update(&resp, s);
                        overlay.paint(&painter, resp.rect, s);
                    });
            });
            overlay
        }
    }
    fn fixture() -> (EditorSession, InstanceId) {
        let s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let root = dm.get_service(names::StarterGui).unwrap();
        let gui = dm.create(names::ScreenGui).unwrap();
        dm.set_parent(gui, Some(root)).unwrap();
        let id = dm.create(names::TextButton).unwrap();
        dm.set_parent(id, Some(gui)).unwrap();
        dm.set_property(id, names::Size, Variant::UDim2(UDim2::new(0.25, 0, 0., 60)))
            .unwrap();
        dm.set_property(
            id,
            names::Position,
            Variant::UDim2(UDim2::new(0.5, 0, 0.5, 0)),
        )
        .unwrap();
        dm.set_property(
            id,
            names::AnchorPoint,
            Variant::Vector2(Vector2::new(0.5, 0.5)),
        )
        .unwrap();
        drop(dm);
        (s, id)
    }
    fn prop(s: &EditorSession, id: InstanceId, key: &str) -> UDim2 {
        let Some(Variant::UDim2(v)) = s.dm.borrow().property(id, key) else {
            panic!()
        };
        v
    }
    #[test]
    fn move_selects_and_escape_discards_preview() {
        let (mut s, id) = fixture();
        let mut h = Harness::default();
        let p = pos2(200., 150.);
        let q = pos2(240., 165.);
        h.frame(&mut s, p, None, false);
        assert!(h.frame(&mut s, p, Some(true), false).consumed);
        assert_eq!(s.primary(), Some(id));
        let original = prop(&s, id, names::Position);
        let preview = h.frame(&mut s, q, None, false);
        assert_eq!(preview.selected(&s).unwrap().rect.min.x, 190.);
        assert_eq!(prop(&s, id, names::Position), original);
        h.frame(&mut s, q, None, true);
        h.frame(&mut s, q, Some(false), false);
        assert_eq!(prop(&s, id, names::Position), original);
        assert!(!s.dirty);
        h.frame(&mut s, p, Some(true), false);
        h.frame(&mut s, q, Some(false), false);
        assert_eq!(prop(&s, id, names::Position), UDim2::new(0.5, 40, 0.5, 15));
        s.undo();
        assert_eq!(prop(&s, id, names::Position), original);
    }
    #[test]
    fn resize_keeps_opposite_corner_and_records_one_edit() {
        let (mut s, id) = fixture();
        let mut h = Harness::default();
        s.select(id, false);
        let p = pos2(150., 120.);
        h.frame(&mut s, p, None, false);
        h.frame(&mut s, p, Some(true), false);
        h.frame(&mut s, pos2(125., 110.), None, false);
        let result = h.frame(&mut s, pos2(110., 90.), Some(false), false);
        let r = result.selected(&s).unwrap().rect;
        assert_eq!(r.min, Vector2::new(110., 90.));
        assert_eq!(r.max, Vector2::new(250., 180.));
        assert_eq!(prop(&s, id, names::Size), UDim2::new(0.25, 40, 0., 90));
        s.undo();
        assert_eq!(prop(&s, id, names::Position), UDim2::new(0.5, 0, 0.5, 0));
        assert_eq!(prop(&s, id, names::Size), UDim2::new(0.25, 0, 0., 60));
        s.redo();
        assert_eq!(
            prop(&s, id, names::Position),
            UDim2::new(0.5, -20, 0.5, -15)
        );
    }
}

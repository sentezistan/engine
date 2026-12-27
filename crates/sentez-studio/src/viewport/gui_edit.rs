use crate::{
    config::viewport_metrics,
    session::{EditorSession, Tool},
    ui::rgb,
};
use egui::{CursorIcon, Painter, Pos2, Rect, Response, Stroke, Vec2};
use sentez_dom::gui::{self, Element, Placement};
use sentez_types::{names, Variant, Vector2};
use std::rc::Rc;
mod cache;
mod group;
mod inline;

#[derive(Default)]
pub(super) struct Editor {
    drag: Option<Drag>,
    reorder: Option<Reorder>,
    cache: cache::LayoutCache,
    group: Option<group::Group>,
    inline: Option<inline::Inline>,
}
mod anchor;
mod reorder;
mod snap;
mod toolbar;
mod transform;
use reorder::{layout, Layout, Reorder};
use transform::parent_size;
struct Drag {
    parent: Vec2,
    epoch: u64,
    start: Placement,
    anchor: Vector2,
    extent: Vec2,
    origin: Pos2,
    edge: Vec2,
    anchor_origin: Option<Pos2>,
    targets: Option<snap::Targets>,
}
#[derive(Default)]
pub(super) struct Overlay {
    elements: Rc<[Element]>,
    hot: Option<Vec2>,
    anchor_hot: bool,
    guides: Vec<[Pos2; 2]>,
    anchor: Option<Vector2>,
    insert: Option<[Pos2; 2]>,
    editing: Option<sentez_types::InstanceId>,
    pub consumed: bool,
    pub hover: bool,
}
fn screen(r: sentez_types::Rect, origin: Pos2) -> Rect {
    Rect::from_min_max(
        origin + egui::vec2(r.min.x, r.min.y),
        origin + egui::vec2(r.max.x, r.max.y),
    )
}
fn handles(e: &Element, origin: Pos2) -> impl Iterator<Item = (Pos2, Vec2)> {
    let rect = screen(e.rect, origin);
    let clip = screen(e.clip, origin);
    [
        (-1., -1.),
        (0., -1.),
        (1., -1.),
        (1., 0.),
        (1., 1.),
        (0., 1.),
        (-1., 1.),
        (-1., 0.),
    ]
    .into_iter()
    .map(|(x, y)| egui::vec2(x, y))
    .map(move |d| (rect.center() + d * rect.size() / 2., d))
    .filter(move |(p, _)| clip.contains(*p))
}
fn nearest_handle(points: impl Iterator<Item = (Pos2, Vec2)>, p: Pos2) -> Option<Vec2> {
    points
        .map(|(a, d)| (a.distance(p), d))
        .filter(|(distance, _)| *distance <= viewport_metrics().gui_hit_radius)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, d)| d)
}

#[test]
fn overlapping_handles_choose_the_nearest_then_the_first() {
    let points = [
        (Pos2::ZERO, egui::vec2(-1., 0.)),
        (egui::pos2(6., 0.), egui::vec2(1., 0.)),
    ];
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(5., 0.)),
        Some(egui::vec2(1., 0.))
    );
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(3., 0.)),
        Some(egui::vec2(-1., 0.))
    );
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(15., 0.)),
        Some(egui::vec2(1., 0.))
    );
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
            parent: parent_size(&dm, id)?,
            epoch: s.documents.epoch,
            start: Placement { id, position, size },
            anchor,
            extent: screen(e.rect, Pos2::ZERO).size(),
            origin,
            edge,
            anchor_origin: None,
            targets: None,
        })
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
        commit(s, tool, std::iter::once((self.start, next)));
    }
}
fn commit(
    s: &mut EditorSession,
    tool: Tool,
    changes: impl Iterator<Item = (Placement, Placement)>,
) {
    let mut changed = changes.filter(|(before, after)| before != after).peekable();
    if changed.peek().is_none() {
        return;
    }
    s.edit(tool.undo_label(), None, |dm| {
        for (before, next) in changed {
            if before.position != next.position {
                let _ = dm.set_property(next.id, names::Position, Variant::UDim2(next.position));
            }
            if before.size != next.size {
                let _ = dm.set_property(next.id, names::Size, Variant::UDim2(next.size));
            }
        }
    });
}
impl Overlay {
    fn selected(&self, s: &EditorSession) -> Option<Element> {
        let id = s.primary()?;
        self.elements.iter().find(|e| e.id == id).cloned()
    }
    pub fn paint(&self, painter: &Painter, rect: Rect, s: &EditorSession) {
        sentez_render::gui::paint_editable(
            painter,
            rect,
            &s.dm.borrow(),
            &self.elements,
            self.editing,
        );
        if self.editing.is_some() {
            return;
        }
        if let Some(e) = self.bounds(s) {
            let st = &sentez_render::style().selection;
            let stroke = Stroke::new(st.outline_width, rgb(st.outline));
            let clipped = painter.with_clip_rect(screen(e.clip, rect.min));
            clipped.rect_stroke(screen(e.rect, rect.min), 0., stroke);
            let m = viewport_metrics();
            for line in &self.guides {
                painter.line_segment(*line, Stroke::new(m.gui_snap_width, rgb(m.gui_snap_color)));
            }
            if let Some(line) = self.insert {
                painter.line_segment(
                    line.map(|p| rect.min + p.to_vec2()),
                    Stroke::new(m.gui_insert_width, rgb(m.gui_handle_hot)),
                );
            }
            if self.locked(s) {
                return;
            }
            self.paint_anchor(painter, s, &e, rect.min);
            for (p, edge) in handles(&e, rect.min) {
                let (fill, border) = if self.hot == Some(edge) {
                    (m.gui_handle_hot, m.gui_handle_dark)
                } else {
                    (m.gui_handle_dark, m.gui_handle_border)
                };
                let r = Rect::from_center_size(p, Vec2::splat(m.gui_handle_radius * 2.));
                painter.rect_filled(r, m.gui_handle_round, rgb(fill));
                painter.rect_stroke(
                    r.expand(m.gui_handle_stroke / 2.),
                    m.gui_handle_round,
                    Stroke::new(m.gui_handle_stroke, rgb(border)),
                );
            }
        }
    }
}
impl Editor {
    pub fn update_blocked(
        &mut self,
        resp: &Response,
        s: &mut EditorSession,
        blocked: bool,
    ) -> Overlay {
        let mut out = Overlay::default();
        if s.is_playing() {
            self.inline = None;
            self.cache = Default::default();
            self.drag = None;
            self.reorder = None;
            self.group = None;
            return out;
        }
        let rect = resp.rect;
        let size = Vector2::new(rect.width(), rect.height());
        out.elements = self.cache.layout(s, size);
        if let Some(edit) = &self.inline {
            out.editing = Some(edit.id);
            out.consumed = true;
            out.hover = true;
            return out;
        }
        if blocked || s.tool == Tool::None {
            self.drag = None;
            self.reorder = None;
            self.group = None;
            return out;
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
        out.consumed = self.drag.is_some() || self.reorder.is_some() || self.group.is_some();
        if cancel
            || (!down && !released)
            || self.group.as_ref().is_some_and(|g| !g.valid(s))
            || self.reorder.as_ref().is_some_and(|d| {
                d.epoch != s.documents.epoch || out.selected(s).map(|e| e.id) != Some(d.id)
            })
            || self.drag.as_ref().is_some_and(|d| {
                d.epoch != s.documents.epoch || out.selected(s).map(|e| e.id) != Some(d.start.id)
            })
        {
            self.drag = None;
            self.reorder = None;
            self.group = None;
        }
        if self.drag.is_none()
            && self.reorder.is_none()
            && self.group.is_none()
            && !cancel
            && !pressed
            && !down
            && !ctx.wants_keyboard_input()
            && !ctx.memory(|m| m.any_popup_open())
        {
            transform::nudge(ctx, s, &out.elements);
        }
        let Some(p) = pos else { return out };
        if let Some(group) = &self.group {
            let next = group.preview(p, ctx.input(|i| i.modifiers));
            out.elements = self.cache.preview(s, size, &next);
            out.hot = Some(group.edge);
            if released {
                group.commit(s, &next);
                self.group = None;
            }
            return out;
        }
        if let Some(d) = &self.reorder {
            if let Some((ids, line)) = d.preview(p - rect.min.to_vec2()) {
                out.insert = Some(line);
                if released {
                    d.commit(s, &ids);
                }
            }
            if released {
                self.reorder = None;
            }
            return out;
        }
        if !cancel && (resp.hovered() || resp.is_pointer_button_down_on() || resp.clicked()) {
            let selected = out.bounds(s).filter(|_| !out.locked(s));
            let grip = selected.and_then(|e| {
                if self.drag.is_none() && s.selection.len() == 1 && anchor::hit(s, &e, rect.min, p)
                {
                    out.anchor_hot = true;
                    Some((e, Vec2::ZERO))
                } else {
                    nearest_handle(handles(&e, rect.min), p).map(|d| (e, d))
                }
            });
            let local = p - rect.min;
            if grip.is_none() && resp.clicked() && !ctx.input(|i| i.modifiers.alt) {
                let double = resp.double_clicked();
                if double || ctx.input(|i| i.modifiers == egui::Modifiers::NONE) {
                    if let Some(id) = gui::hit(&out.elements, Vector2::new(local.x, local.y)) {
                        if let Some(edit) = inline::Inline::start(s, id, double) {
                            s.select(id, false);
                            self.inline = Some(edit);
                            self.drag = None;
                            self.reorder = None;
                            out.editing = Some(id);
                            out.consumed = true;
                            out.hover = true;
                            return out;
                        }
                    }
                }
            }
            let hit = grip.or_else(|| {
                let id = gui::hit(&out.elements, Vector2::new(local.x, local.y))?;
                out.elements
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| (e.clone(), Vec2::ZERO))
            });
            if let Some((e, edge)) = hit {
                out.hover = true;
                let mode = layout(&s.dm.borrow(), e.id);
                out.hot = Some(edge);
                ctx.set_cursor_icon(match (edge.x, edge.y) {
                    _ if out.anchor_hot => CursorIcon::Crosshair,
                    (0., 0.) if mode == Layout::Grid => CursorIcon::Default,
                    (0., 0.) => CursorIcon::Move,
                    (_, 0.) => CursorIcon::ResizeHorizontal,
                    (0., _) => CursorIcon::ResizeVertical,
                    (x, y) if x == y => CursorIcon::ResizeNwSe,
                    _ => CursorIcon::ResizeNeSw,
                });
                if pressed {
                    if s.selection.len() > 1 && s.selection.contains(&e.id) {
                        self.group = group::Group::begin(s, &out, p, edge);
                        out.consumed = true;
                        return out;
                    }
                    s.select(e.id, false);
                    match mode {
                        _ if out.anchor_hot => {
                            let min = screen(e.rect, rect.min).min;
                            self.drag = Drag::begin(s, e, p, edge).map(|mut d| {
                                d.anchor_origin = Some(min);
                                d
                            });
                        }
                        Layout::Grid => {}
                        Layout::List(horizontal) if edge == Vec2::ZERO => {
                            self.reorder = Reorder::begin(
                                s,
                                e.id,
                                p - rect.min.to_vec2(),
                                horizontal,
                                &out.elements,
                            );
                        }
                        _ => {
                            let targets = snap::Targets::collect(s, &e, &out.elements, rect.min);
                            self.drag = Drag::begin(s, e, p, edge).map(|mut d| {
                                d.targets = Some(targets);
                                d
                            });
                        }
                    }
                    out.consumed = true;
                }
            }
        }
        if let Some(d) = &self.drag {
            out.consumed = true;
            if let Some(min) = d.anchor_origin {
                ctx.set_cursor_icon(CursorIcon::Crosshair);
                out.anchor_hot = true;
                if p != d.origin {
                    let a = d.anchor_at(min, p, ctx.input(|i| i.modifiers.shift));
                    out.anchor = Some(a);
                    if released {
                        d.commit_anchor(s, a);
                    }
                }
                if released {
                    self.drag = None;
                }
                return out;
            }
            out.hot = Some(d.edge);
            let mods = ctx.input(|i| i.modifiers);
            let aligned = match &d.targets {
                Some(targets) if p != d.origin => {
                    d.origin + targets.align(p - d.origin, d.edge, mods, &mut out.guides)
                }
                _ => p,
            };
            let next = d.placement(aligned, mods);
            if next.position != d.start.position || next.size != d.start.size {
                out.elements = self.cache.preview(s, size, &[next]);
            }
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
                        overlay = self.editor.update_blocked(&resp, s, false);
                        overlay.paint(&painter, resp.rect, s);
                    });
            });
            overlay
        }
    }
    pub(super) fn fixture() -> (EditorSession, InstanceId) {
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
    fn list_reorder_is_one_edit_and_grid_blocks_drag() {
        let (mut s, id) = fixture();
        let (other, list, parent) = {
            let mut dm = s.dm.borrow_mut();
            let parent = dm.parent(id).unwrap();
            let other = dm.create(names::Frame).unwrap();
            let list = dm.create(names::UIListLayout).unwrap();
            for child in [other, list] {
                dm.set_parent(child, Some(parent)).unwrap();
            }
            dm.set_property(id, names::LayoutOrder, Variant::Int(7))
                .unwrap();
            (other, list, parent)
        };
        assert!(matches!(layout(&s.dm.borrow(), id), Layout::List(_)));
        let d = Reorder {
            id,
            epoch: s.documents.epoch,
            origin: Pos2::ZERO,
            horizontal: layout(&s.dm.borrow(), id) == Layout::List(true),
            siblings: vec![
                (id, Rect::from_min_max(Pos2::ZERO, pos2(10., 10.))),
                (other, Rect::from_min_max(pos2(10., 10.), pos2(20., 20.))),
            ],
        };
        let (ids, _) = d.preview(pos2(15., 15.)).unwrap();
        assert_eq!(ids, [other, id]);
        d.commit(&mut s, &ids);
        assert_eq!(
            s.dm.borrow().property(id, names::LayoutOrder),
            Some(Variant::Int(1))
        );
        s.undo();
        assert_eq!(
            s.dm.borrow().property(id, names::LayoutOrder),
            Some(Variant::Int(7))
        );
        let mut dm = s.dm.borrow_mut();
        dm.set_parent(list, None).unwrap();
        let grid = dm.create(names::UIGridLayout).unwrap();
        dm.set_parent(grid, Some(parent)).unwrap();
        assert!(layout(&dm, id) == Layout::Grid);
    }
    #[test]
    fn corner_modifiers_preserve_aspect_or_anchor() {
        let (s, id) = fixture();
        let drag = Drag {
            parent: egui::vec2(400., 300.),
            epoch: s.documents.epoch,
            start: Placement {
                id,
                position: prop(&s, id, names::Position),
                size: prop(&s, id, names::Size),
            },
            anchor: Vector2::new(0.5, 0.5),
            extent: egui::vec2(100., 60.),
            origin: Pos2::ZERO,
            edge: egui::vec2(1., 1.),
            anchor_origin: None,
            targets: None,
        };
        let result = drag.placement(pos2(50., 0.), egui::Modifiers::SHIFT);
        assert_eq!(result.size, UDim2::new(0.375, 0, 0., 90));
        let result = drag.placement(pos2(50., 0.), egui::Modifiers::CTRL);
        assert_eq!(result.size, UDim2::new(0.5, 0, 0., 60));
        assert_eq!(result.position, drag.start.position);
    }
    #[test]
    fn inline_text_click_policy_cancel_and_undo() {
        let (mut s, id) = fixture();
        let original = s.dm.borrow().property(id, names::Text);
        assert!(inline::Inline::start(&s, id, false).is_none());
        let mut draft = inline::Inline::start(&s, id, true).unwrap();
        draft.text.push('!');
        draft.finish(&mut s, false);
        assert_eq!(s.dm.borrow().property(id, names::Text), original);
        let mut draft = inline::Inline::start(&s, id, true).unwrap();
        draft.text.push('!');
        draft.finish(&mut s, true);
        assert_ne!(s.dm.borrow().property(id, names::Text), original);
        s.undo();
        assert_eq!(s.dm.borrow().property(id, names::Text), original);
        let textbox = s.dm.borrow_mut().create(names::TextBox).unwrap();
        assert!(inline::Inline::start(&s, textbox, false).is_some());
    }
    #[test]
    fn group_drag_previews_both_objects_and_undo_restores_both() {
        let (mut s, id) = fixture();
        let other = {
            let mut dm = s.dm.borrow_mut();
            let parent = dm.parent(id);
            let other = dm.create(names::Frame).unwrap();
            dm.set_parent(other, parent).unwrap();
            dm.set_property(
                other,
                names::Size,
                Variant::UDim2(UDim2::new(0., 40, 0., 40)),
            )
            .unwrap();
            dm.set_property(
                other,
                names::Position,
                Variant::UDim2(UDim2::new(0., 10, 0., 10)),
            )
            .unwrap();
            other
        };
        s.select(id, false);
        s.select(other, true);
        let mut h = Harness::default();
        let p = pos2(185., 150.);
        h.frame(&mut s, p, None, false);
        h.frame(&mut s, p, Some(true), false);
        let q = pos2(205., 150.);
        let preview = h.frame(&mut s, q, None, false);
        assert_eq!(preview.bounds(&s).unwrap().rect.min.x, 30.);
        assert_eq!(preview.bounds(&s).unwrap().rect.max.x, 270.);
        assert_eq!(prop(&s, other, names::Position).x.offset, 10);
        h.frame(&mut s, q, Some(false), false);
        assert_eq!(s.selection, vec![id, other]);
        assert_eq!(prop(&s, id, names::Position).x.scale, 0.55);
        assert_eq!(prop(&s, other, names::Position).x.offset, 30);
        s.undo();
        assert_eq!(prop(&s, id, names::Position).x.scale, 0.5);
        assert_eq!(prop(&s, other, names::Position).x.offset, 10);
    }
    #[test]
    fn layout_cache_invalidates_on_edits_and_resize() {
        let (mut s, id) = fixture();
        let mut cache = cache::LayoutCache::default();
        let size = Vector2::new(400., 300.);
        let a = cache.layout(&s, size);
        assert!(Rc::ptr_eq(&a, &cache.layout(&s, size)));
        let b = cache.layout(&s, Vector2::new(600., 300.));
        assert!(!Rc::ptr_eq(&a, &b));
        s.set_property(id, names::Visible, Variant::Bool(false));
        let c = cache.layout(&s, Vector2::new(600., 300.));
        assert!(!c.iter().any(|e| e.id == id));
        s.undo();
        assert!(cache.layout(&s, size).iter().any(|e| e.id == id));
    }
    #[test]
    fn anchor_drag_preserves_bounds_and_undo_restores_both_properties() {
        let (mut s, id) = fixture();
        let mut h = Harness::default();
        s.select(id, false);
        let p = pos2(200., 150.);
        let q = pos2(246., 135.);
        let before = h.frame(&mut s, p, None, false).selected(&s).unwrap().rect;
        let pos = prop(&s, id, names::Position);
        assert!(h.frame(&mut s, p, Some(true), false).anchor_hot);
        let preview = h.frame(&mut s, q, None, false);
        assert_eq!(preview.anchor, Some(Vector2::new(1., 0.25)));
        assert_eq!(prop(&s, id, names::Position), pos);
        h.frame(&mut s, q, Some(false), false);
        let after = h.frame(&mut s, q, None, false).selected(&s).unwrap().rect;
        assert_eq!(before, after);
        assert_eq!(
            s.dm.borrow().property(id, names::AnchorPoint),
            Some(Variant::Vector2(Vector2::new(1., 0.25)))
        );
        s.undo();
        assert_eq!(prop(&s, id, names::Position), pos);
        assert_eq!(
            s.dm.borrow().property(id, names::AnchorPoint),
            Some(Variant::Vector2(Vector2::new(0.5, 0.5)))
        );
    }
    #[test]
    fn move_selects_and_escape_discards_preview() {
        let (mut s, id) = fixture();
        let mut h = Harness::default();
        let p = pos2(185., 150.);
        let q = pos2(225., 165.);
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
        assert_eq!(prop(&s, id, names::Position), UDim2::new(0.6, 0, 0.55, 0));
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
        assert_eq!(prop(&s, id, names::Size), UDim2::new(0.35, 0, 0., 90));
        s.undo();
        assert_eq!(prop(&s, id, names::Position), UDim2::new(0.5, 0, 0.5, 0));
        assert_eq!(prop(&s, id, names::Size), UDim2::new(0.25, 0, 0., 60));
        s.redo();
        assert_eq!(prop(&s, id, names::Position), UDim2::new(0.45, 0, 0.45, 0));
    }
}

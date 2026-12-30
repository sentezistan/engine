use crate::{
    config::viewport_metrics,
    session::{gui_text::GuiText, EditorSession, Tool},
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
    pub(super) play_text: sentez_runtime::play::text_box::TextBoxInput,
}
mod anchor;
mod reorder;
mod rulers;
mod snap;
mod toolbar;
mod transform;
use reorder::{layout, Layout, Reorder};
struct Drag {
    parent: Vec2,
    size_basis: Vec2,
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
    measurement: Option<(Rect, bool)>,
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
        let (parent, size_basis) = transform::bases(&dm, &e);
        Some(Self {
            parent,
            size_basis,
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
            if let Some((parent, moving)) = self.measurement {
                rulers::draw(painter, screen(e.rect, rect.min), parent, moving);
            }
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
            self.cache = Default::default();
            self.drag = None;
            self.reorder = None;
            self.group = None;
            return out;
        }
        self.play_text.clear();
        let rect = resp.rect;
        let size = Vector2::new(rect.width(), rect.height());
        out.elements = self.cache.layout_with_fonts(s, size, Some(&resp.ctx));
        if let Some(edit) = &s.gui_text {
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
            out.elements = self.cache.preview(ctx, s, size, &next);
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
                        if let Some(edit) = GuiText::start(s, id, double) {
                            s.select(id, false);
                            s.gui_text = Some(edit);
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
                            let targets = snap::Targets::collect(s, &e, &out.elements, rect);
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
            out.measurement = d
                .targets
                .as_ref()
                .and_then(|t| t.parent)
                .map(|parent| (parent, d.edge == Vec2::ZERO));
            let mods = ctx.input(|i| i.modifiers);
            let aligned = match &d.targets {
                Some(targets) if p != d.origin => {
                    d.origin + targets.align(p - d.origin, d.edge, mods, &mut out.guides)
                }
                _ => p,
            };
            let next = d.placement(aligned, mods);
            if next.position != d.start.position || next.size != d.start.size {
                out.elements = self.cache.preview(ctx, s, size, &[next]);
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
mod tests;

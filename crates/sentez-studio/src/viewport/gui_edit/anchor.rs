use super::transform::adjust;
use super::{
    handles, names, rgb, screen, viewport_metrics, Drag, EditorSession, Element, Overlay, Painter,
    Pos2, Rect, Stroke, Tool, Variant, Vec2, Vector2,
};

const CENTER: f32 = 1. / 2.;
fn current(s: &EditorSession, e: &Element) -> Vector2 {
    match s.dm.borrow().property(e.id, names::AnchorPoint) {
        Some(Variant::Vector2(v)) => v,
        _ => Vector2::ZERO,
    }
}

fn point(bounds: Rect, a: Vector2) -> Pos2 {
    bounds.min + egui::vec2(bounds.width() * a.x, bounds.height() * a.y)
}

pub(super) fn hit(s: &EditorSession, e: &Element, origin: Pos2, p: Pos2) -> bool {
    let a = current(s, e);
    let m = viewport_metrics();
    let distance = point(screen(e.rect, origin), a).distance(p);
    if distance > m.gui_anchor_hit {
        return false;
    }
    let corner = |v: f32| v.abs() < m.gui_anchor_corner || (v - 1.).abs() < m.gui_anchor_corner;
    !handles(e, origin).any(|(q, _)| {
        let d = q.distance(p);
        d <= m.gui_hit_radius && (d <= distance || (corner(a.x) && corner(a.y)))
    })
}

impl Overlay {
    pub(super) fn paint_anchor(
        &self,
        painter: &Painter,
        s: &EditorSession,
        e: &Element,
        origin: Pos2,
    ) {
        if s.selection.len() != 1 {
            return;
        }
        let a = self.anchor.unwrap_or_else(|| current(s, e));
        let standard = |v: f32| [0., CENTER, 1.].contains(&v);
        if !self.anchor_hot && standard(a.x) && standard(a.y) && (a.x != CENTER || a.y != CENTER) {
            return;
        }
        let m = viewport_metrics();
        let (fill, stroke) = if self.anchor_hot {
            (m.gui_handle_hot, m.gui_anchor_active)
        } else {
            (m.gui_handle_dark, m.gui_handle_border)
        };
        let p = point(screen(e.rect, origin), a);
        painter.circle_filled(p, m.gui_anchor_radius, rgb(fill));
        painter.circle_stroke(
            p,
            m.gui_anchor_ring,
            Stroke::new(m.gui_handle_stroke, rgb(stroke)),
        );
    }
}

impl Drag {
    pub(super) fn anchor_at(&self, top_left: Pos2, p: Pos2, shift: bool) -> Vector2 {
        let m = viewport_metrics();
        let value = |delta: f32, size: f32| {
            let v = delta / size.max(m.gui_min_size);
            if !shift {
                if let Some(snap) = [0., CENTER, 1.]
                    .into_iter()
                    .find(|&x| (x - v).abs() <= m.gui_anchor_snap)
                {
                    return snap;
                }
            }
            (v * m.gui_anchor_precision).round() / m.gui_anchor_precision
        };
        let d = p - top_left;
        Vector2::new(value(d.x, self.extent.x), value(d.y, self.extent.y))
    }

    pub(super) fn commit_anchor(&self, s: &mut EditorSession, a: Vector2) {
        if a == self.anchor {
            return;
        }
        let mut pos = self.start.position;
        adjust(
            &mut pos.x,
            (a.x - self.anchor.x) * self.extent.x,
            self.parent.x,
        );
        adjust(
            &mut pos.y,
            (a.y - self.anchor.y) * self.extent.y,
            self.parent.y,
        );
        s.edit(Tool::Move.undo_label(), None, |dm| {
            let _ = dm.set_property(self.start.id, names::AnchorPoint, Variant::Vector2(a));
            let _ = dm.set_property(self.start.id, names::Position, Variant::UDim2(pos));
        });
    }
}

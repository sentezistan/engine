use super::transform::{adjust, growth};
use super::{
    layout, screen, viewport_metrics, Drag, EditorSession, Element, Layout, Overlay, Placement,
    Pos2, Tool, Vec2, Vector2,
};
use egui::Modifiers;
use sentez_types::InstanceId;

pub(super) struct Group {
    epoch: u64,
    selection: Vec<InstanceId>,
    members: Vec<(Drag, Vec2)>,
    extent: Vec2,
    origin: Pos2,
    pub(super) edge: Vec2,
}

impl Overlay {
    pub(super) fn bounds(&self, s: &EditorSession) -> Option<Element> {
        let mut e = self.selected(s)?;
        if s.selection.len() > 1 {
            for item in self
                .elements
                .iter()
                .filter(|item| s.selection.contains(&item.id))
            {
                let r = item.rect;
                e.rect.min = Vector2::new(e.rect.min.x.min(r.min.x), e.rect.min.y.min(r.min.y));
                e.rect.max = Vector2::new(e.rect.max.x.max(r.max.x), e.rect.max.y.max(r.max.y));
                e.clip.min = Vector2::new(
                    e.clip.min.x.min(item.clip.min.x),
                    e.clip.min.y.min(item.clip.min.y),
                );
                e.clip.max = Vector2::new(
                    e.clip.max.x.max(item.clip.max.x),
                    e.clip.max.y.max(item.clip.max.y),
                );
            }
        }
        Some(e)
    }

    pub(super) fn locked(&self, s: &EditorSession) -> bool {
        let dm = s.dm.borrow();
        s.selection
            .iter()
            .any(|&id| layout(&dm, id) == Layout::Grid)
    }
}
impl Group {
    pub(super) fn begin(s: &EditorSession, out: &Overlay, p: Pos2, edge: Vec2) -> Option<Self> {
        let bounds = screen(out.bounds(s)?.rect, Pos2::ZERO);
        let mut members = Vec::new();
        for item in out.elements.iter().filter(|e| s.selection.contains(&e.id)) {
            if edge == Vec2::ZERO && layout(&s.dm.borrow(), item.id) != Layout::Free {
                continue;
            }
            let d = Drag::begin(s, item.clone(), p, edge)?;
            let offset = screen(item.rect, Pos2::ZERO).min - bounds.min
                + d.extent * egui::vec2(d.anchor.x, d.anchor.y);
            members.push((d, offset));
        }
        (!members.is_empty()).then(|| Self {
            epoch: s.documents.epoch,
            selection: s.selection.clone(),
            members,
            extent: bounds.size(),
            origin: p,
            edge,
        })
    }

    pub(super) fn valid(&self, s: &EditorSession) -> bool {
        self.epoch == s.documents.epoch && self.selection == s.selection
    }

    pub(super) fn preview(&self, p: Pos2, mods: Modifiers) -> Vec<Placement> {
        let delta = p - self.origin;
        let m = viewport_metrics();
        let size = self.extent.max(Vec2::splat(m.gui_min_size));
        let symmetric = mods.ctrl || mods.command;
        let change = if self.edge == Vec2::ZERO || delta == Vec2::ZERO {
            Vec2::ZERO
        } else {
            growth(delta, self.edge, size, mods).max(Vec2::splat(m.gui_group_min) - size)
        };
        let factor = change / size;
        let mut shift = delta;
        if self.edge != Vec2::ZERO {
            shift = if symmetric {
                -change / 2.
            } else {
                change * self.edge.min(Vec2::ZERO)
            };
        }
        self.members
            .iter()
            .map(|(d, offset)| {
                let mut next = d.start;
                let dp = shift + *offset * factor;
                let ds = d.extent * factor;
                adjust(&mut next.position.x, dp.x, d.parent.x);
                adjust(&mut next.position.y, dp.y, d.parent.y);
                adjust(&mut next.size.x, ds.x, d.size_basis.x);
                adjust(&mut next.size.y, ds.y, d.size_basis.y);
                next
            })
            .collect()
    }
    pub(super) fn commit(&self, s: &mut EditorSession, next: &[Placement]) {
        let tool = if self.edge == Vec2::ZERO {
            Tool::Move
        } else {
            Tool::Scale
        };
        super::commit(
            s,
            tool,
            self.members
                .iter()
                .map(|(d, _)| d.start)
                .zip(next.iter().copied()),
        );
    }
}

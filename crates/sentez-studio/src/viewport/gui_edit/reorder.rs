use super::{screen, viewport_metrics, EditorSession, Element, Tool};
use egui::{Pos2, Rect};
use sentez_dom::{gui, DataModel};
use sentez_types::{names, InstanceId, Variant};

#[derive(PartialEq, Eq, Clone, Copy)]
pub(super) enum Layout {
    Free,
    Grid,
    List(bool),
}

pub(super) fn layout(dm: &DataModel, id: InstanceId) -> Layout {
    let Some(parent) = dm.parent(id) else {
        return Layout::Free;
    };
    if let Some(list) = dm.find_first_child_of_class(parent, names::UIListLayout) {
        Layout::List(gui::list_horizontal(dm, list))
    } else if dm
        .find_first_child_of_class(parent, names::UIGridLayout)
        .is_some()
    {
        Layout::Grid
    } else {
        Layout::Free
    }
}

pub(super) struct Reorder {
    pub id: InstanceId,
    pub epoch: u64,
    pub(super) origin: Pos2,
    pub(super) horizontal: bool,
    pub(super) siblings: Vec<(InstanceId, Rect)>,
}

impl Reorder {
    pub fn begin(
        s: &EditorSession,
        id: InstanceId,
        origin: Pos2,
        horizontal: bool,
        elements: &[Element],
    ) -> Option<Self> {
        let dm = s.dm.borrow();
        let parent = dm.parent(id)?;
        let mut siblings: Vec<_> = elements
            .iter()
            .filter(|e| dm.parent(e.id) == Some(parent))
            .map(|e| (e.id, screen(e.rect, Pos2::ZERO)))
            .collect();
        siblings.sort_by(|a, b| {
            axis(a.1.center(), horizontal).total_cmp(&axis(b.1.center(), horizontal))
        });
        (siblings.len() > 1).then_some(Self {
            id,
            epoch: s.documents.epoch,
            origin,
            horizontal,
            siblings,
        })
    }
    pub fn preview(&self, p: Pos2) -> Option<(Vec<InstanceId>, [Pos2; 2])> {
        if p == self.origin {
            return None;
        }
        let row = self.horizontal;
        let others: Vec<_> = self
            .siblings
            .iter()
            .filter(|(id, _)| *id != self.id)
            .collect();
        let index = others.partition_point(|(_, r)| axis(r.center(), row) <= axis(p, row));
        let gap = viewport_metrics().gui_insert_gap;
        let (r, delta) = match others.get(index) {
            Some((_, r)) => (*r, -gap),
            None => (others.last()?.1, gap),
        };
        let edge = if index == others.len() { r.max } else { r.min };
        let line = if row {
            [
                egui::pos2(edge.x + delta, r.top()),
                egui::pos2(edge.x + delta, r.bottom()),
            ]
        } else {
            [
                egui::pos2(r.left(), edge.y + delta),
                egui::pos2(r.right(), edge.y + delta),
            ]
        };
        let mut ids: Vec<_> = others.into_iter().map(|item| item.0).collect();
        ids.insert(index, self.id);
        Some((ids, line))
    }
    pub fn commit(&self, s: &mut EditorSession, ids: &[InstanceId]) {
        if ids.iter().copied().eq(self.siblings.iter().map(|x| x.0)) {
            return;
        }
        {
            let dm = s.dm.borrow();
            let Some(parent) = dm.parent(self.id) else {
                return;
            };
            if layout(&dm, self.id) != Layout::List(self.horizontal)
                || ids.iter().any(|&id| dm.parent(id) != Some(parent))
            {
                return;
            }
        }
        s.edit(Tool::Move.undo_label(), None, |dm| {
            for (index, &id) in ids.iter().enumerate() {
                let _ = dm.set_property(id, names::LayoutOrder, Variant::Int(index as i64));
            }
        });
    }
}
fn axis(p: Pos2, horizontal: bool) -> f32 {
    if horizontal {
        p.x
    } else {
        p.y
    }
}

use super::{gui, EditorSession, Element, Placement, Rc, Vector2};
use sentez_dom::DataModel;
use sentez_types::InstanceId;
use std::{cell::RefCell, rc::Weak};

#[derive(Default)]
pub(super) struct LayoutCache {
    model: Weak<RefCell<DataModel>>,
    revision: u64,
    epoch: u64,
    size: Vector2,
    roots: Vec<InstanceId>,
    base: Rc<[Element]>,
    preview: Option<(Vec<Placement>, Rc<[Element]>)>,
}

impl LayoutCache {
    pub(super) fn layout(&mut self, s: &EditorSession, size: Vector2) -> Rc<[Element]> {
        let model = Rc::downgrade(&s.dm);
        let mut dm = s.dm.borrow_mut();
        if !self.model.ptr_eq(&model)
            || self.revision != dm.revision()
            || self.epoch != s.documents.epoch
            || self.size != size
        {
            self.roots = gui::screens(&dm, false);
            self.base = gui::layout(&dm, &self.roots, size).into();
            gui::publish(&mut dm, &self.roots, &self.base, size);
            self.model = model;
            self.revision = dm.revision();
            self.epoch = s.documents.epoch;
            self.size = size;
            self.preview = None;
        }
        self.base.clone()
    }
    pub(super) fn preview(
        &mut self,
        s: &EditorSession,
        size: Vector2,
        next: &[Placement],
    ) -> Rc<[Element]> {
        if let Some((p, elements)) = &self.preview {
            if p.as_slice() == next {
                return elements.clone();
            }
        }
        let result: Rc<[Element]> =
            gui::layout_preview_many(&s.dm.borrow(), &self.roots, size, next).into();
        self.preview = Some((next.to_vec(), result.clone()));
        result
    }
}

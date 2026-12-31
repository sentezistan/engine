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
    pixels_per_point: Option<f32>,
    font_revision: Option<(u64, bool)>,
    roots: Vec<InstanceId>,
    base: Rc<[Element]>,
    preview: Option<(Vec<Placement>, Rc<[Element]>)>,
}

impl LayoutCache {
    #[cfg(test)]
    pub(super) fn layout(&mut self, s: &EditorSession, size: Vector2) -> Rc<[Element]> {
        self.layout_with_fonts(s, size, None)
    }

    pub(super) fn layout_with_fonts(
        &mut self,
        s: &EditorSession,
        size: Vector2,
        ctx: Option<&egui::Context>,
    ) -> Rc<[Element]> {
        let pixels_per_point = ctx.map(|ctx| ctx.pixels_per_point());
        let font_revision = ctx.map(sentez_render::gui::font_revision);
        let model = Rc::downgrade(&s.dm);
        let mut dm = s.dm.borrow_mut();
        if !self.model.ptr_eq(&model)
            || self.revision != dm.revision()
            || self.epoch != s.documents.epoch
            || self.size != size
            || self.pixels_per_point != pixels_per_point
            || self.font_revision != font_revision
        {
            self.roots = gui::screens(&dm, false);
            self.base = match ctx {
                Some(ctx) => sentez_render::gui::layout_gui(ctx, &mut dm, &self.roots, size),
                None => gui::layout_and_publish(&mut dm, &self.roots, size),
            }
            .into();
            self.pixels_per_point = pixels_per_point;
            self.font_revision = font_revision;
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
        ctx: &egui::Context,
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
            sentez_render::gui::preview_gui(ctx, &s.dm.borrow(), &self.roots, size, next).into();
        self.preview = Some((next.to_vec(), result.clone()));
        result
    }
}

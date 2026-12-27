use super::{names, screen, EditorSession, Overlay, Rect, Variant};
use egui::Ui;
use sentez_runtime::play::text_box::{Field, Outcome};
use sentez_types::InstanceId;

pub(super) struct Inline {
    pub(super) id: InstanceId,
    epoch: u64,
    original: String,
    select_all: bool,
    pub(super) field: Field,
}

impl Inline {
    pub(super) fn start(s: &EditorSession, id: InstanceId, double: bool) -> Option<Self> {
        let dm = s.dm.borrow();
        let textbox = dm.is_a(id, names::TextBox);
        if !(textbox || double && (dm.is_a(id, names::TextLabel) || dm.is_a(id, names::TextButton)))
        {
            return None;
        }
        let Variant::String(text) = dm.property(id, names::Text)? else {
            return None;
        };
        let multiline =
            textbox && matches!(dm.property(id, names::MultiLine), Some(Variant::Bool(true)));
        Some(Self {
            id,
            epoch: s.documents.epoch,
            original: text.clone(),
            select_all: double,
            field: Field::new(id, text, multiline),
        })
    }

    pub(super) fn finish(self, s: &mut EditorSession, save: bool) {
        if save && self.epoch == s.documents.epoch && self.field.text != self.original {
            let current = s.dm.borrow().property(self.id, names::Text);
            if current == Some(Variant::String(self.original)) {
                s.set_property(self.id, names::Text, Variant::String(self.field.text));
            }
        }
    }

    fn show(&mut self, ui: &mut Ui, s: &EditorSession, bounds: Rect) -> Option<bool> {
        let id = ui.id().with((self.id, self.epoch));
        let (_, outcome) = self.field.show(ui, &s.dm.borrow(), id, bounds);
        match outcome {
            Outcome::Started => {
                if self.select_all {
                    crate::ui::widgets::select_all_text(ui, id, &self.field.text);
                }
                None
            }
            Outcome::Editing => None,
            Outcome::Submit => Some(true),
            Outcome::Cancel => Some(false),
        }
    }
}

impl super::Editor {
    pub(in super::super) fn show_inline(
        &mut self,
        ui: &mut Ui,
        s: &mut EditorSession,
        rect: Rect,
        out: &Overlay,
    ) {
        let Some(edit) = &mut self.inline else { return };
        let save = if edit.epoch != s.documents.epoch || s.primary() != Some(edit.id) {
            Some(true)
        } else if let Some(item) = out.selected(s) {
            let bounds = screen(item.rect, rect.min)
                .intersect(screen(item.clip, rect.min))
                .intersect(rect);
            if bounds.is_positive() {
                edit.show(ui, s, bounds)
            } else {
                Some(true)
            }
        } else {
            Some(true)
        };
        if let Some(save) = save {
            if let Some(edit) = self.inline.take() {
                edit.finish(s, save);
            }
        }
    }
}

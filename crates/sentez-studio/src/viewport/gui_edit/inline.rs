use super::{names, screen, EditorSession, Overlay, Rect, Variant};
use crate::session::gui_text::GuiText;
use egui::Ui;
use sentez_runtime::play::text_box::{Field, Outcome};
use sentez_types::InstanceId;

impl GuiText {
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
        let Some(mut edit) = s.gui_text.take() else {
            return;
        };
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
        match save {
            Some(save) => edit.finish(s, save),
            None => s.gui_text = Some(edit),
        }
    }
}

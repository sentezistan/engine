use super::{names, screen, EditorSession, Overlay, Rect, Variant};
use egui::{TextEdit, Ui};
use sentez_types::InstanceId;

pub(super) struct Inline {
    pub(super) id: InstanceId,
    epoch: u64,
    pub(super) text: String,
    original: String,
    multiline: bool,
    fresh: bool,
    select_all: bool,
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
            text,
            multiline,
            fresh: true,
            select_all: double,
        })
    }

    pub(super) fn finish(self, s: &mut EditorSession, save: bool) {
        if save && self.epoch == s.documents.epoch && self.text != self.original {
            let current = s.dm.borrow().property(self.id, names::Text);
            if current == Some(Variant::String(self.original)) {
                s.set_property(self.id, names::Text, Variant::String(self.text));
            }
        }
    }

    fn show(&mut self, ui: &mut Ui, s: &EditorSession, bounds: Rect) -> Option<bool> {
        let id = ui.id().with((self.id, self.epoch));
        let mut widget = if self.multiline {
            TextEdit::multiline(&mut self.text)
        } else {
            TextEdit::singleline(&mut self.text)
        };
        if let Some(size) =
            s.dm.borrow()
                .property(self.id, names::TextSize)
                .and_then(|v| v.as_f64())
                .filter(|n| *n >= 1.)
        {
            widget = widget.font(egui::FontId::proportional(size as f32));
        }
        let response = ui.put(bounds, widget.id(id).desired_width(bounds.width()));
        if self.fresh {
            self.fresh = false;
            response.request_focus();
            if self.select_all {
                crate::ui::widgets::select_all_text(ui, id, &self.text);
            }
            return None;
        }
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            return Some(false);
        }
        (response.lost_focus()
            || response.clicked_elsewhere()
            || (!self.multiline && ui.input(|i| i.key_pressed(egui::Key::Enter))))
        .then_some(true)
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

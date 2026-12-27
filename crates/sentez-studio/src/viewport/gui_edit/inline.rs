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
        let (tint, horizontal, vertical) = sentez_render::gui::text_style(&s.dm.borrow(), self.id);
        let widget = widget
            .frame(false)
            .margin(egui::Vec2::ZERO)
            .min_size(bounds.size())
            .text_color(tint)
            .horizontal_align(horizontal)
            .vertical_align(vertical)
            .desired_rows(1);
        let response = ui
            .scope(|ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(bounds));
                ui.put(bounds, widget.id(id).desired_width(bounds.width()))
            })
            .inner;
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

impl Inline {
    pub(super) fn start_play(s: &EditorSession, id: InstanceId) -> Option<Self> {
        let mut field = Self::start(s, id, false)?;
        let dm = s.dm.borrow();
        if dm.property(id, names::TextEditable) == Some(Variant::Bool(false)) {
            return None;
        }
        if dm.property(id, names::ClearTextOnFocus) == Some(Variant::Bool(true)) {
            field.text.clear();
        }
        Some(field)
    }
}
impl super::Editor {
    pub(in super::super) fn play_text(
        &mut self,
        ui: &mut Ui,
        resp: &egui::Response,
        s: &EditorSession,
        items: &[super::Element],
        painter: &egui::Painter,
    ) -> bool {
        let rect = resp.rect;
        let Some(play) = s.play.as_ref() else {
            return false;
        };
        let rt = &play.runtime;
        let clicked = resp
            .clicked()
            .then_some(resp.interact_pointer_pos())
            .flatten()
            .and_then(|p| {
                let v = p - rect.min;
                super::gui::hit(items, super::Vector2::new(v.x, v.y))
            });
        if let Some(id) = clicked {
            if self.play_text.as_ref().is_none_or(|e| e.id != id) {
                if let Some(previous) = self.play_text.take() {
                    rt.text_box_focus(previous.id, false, false);
                }
                self.play_text = Inline::start_play(s, id);
                if self.play_text.is_some() {
                    rt.text_box_focus(id, true, false);
                }
            }
        }
        let current = self.play_text.as_ref().map(|e| e.id);
        sentez_render::gui::paint_editable(painter, rect, &s.dm.borrow(), items, current);
        let Some(edit) = &mut self.play_text else {
            return false;
        };
        let bounds = items.iter().find(|e| e.id == edit.id).map(|e| {
            screen(e.rect, rect.min)
                .intersect(screen(e.clip, rect.min))
                .intersect(rect)
        });
        let mut done = true;
        if let Some(bounds) = bounds.filter(|r| r.is_positive()) {
            let result = edit.show(ui, s, bounds);
            if edit.text != edit.original {
                let _ = s.dm.borrow_mut().set_property(
                    edit.id,
                    names::Text,
                    Variant::String(edit.text.clone()),
                );
                edit.original.clone_from(&edit.text);
            }
            done = result.is_some() || !ui.input(|i| i.focused);
        }
        if done {
            let enter = !edit.multiline && ui.input(|i| i.key_pressed(egui::Key::Enter));
            rt.text_box_focus(edit.id, false, enter);
            self.play_text = None;
        }
        true
    }
}

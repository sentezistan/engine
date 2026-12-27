//! `TextBox`: the text field drawn over it, and focus and typing in a running game.

use super::input::Targets;
use egui::{Context, Painter, Response, TextEdit, Ui};
use sentez_dom::{gui::Element, DataModel};
use sentez_luau::LuauRuntime;
use sentez_types::{names, InstanceId, Variant};

/// An open text field over a GUI object with a `Text` property.
pub struct Field {
    pub id: InstanceId,
    pub text: String,
    pub multiline: bool,
    fresh: bool,
}

pub enum Outcome {
    /// First frame: the field has just taken keyboard focus.
    Started,
    Editing,
    Submit,
    Cancel,
}

impl Field {
    pub fn new(id: InstanceId, text: String, multiline: bool) -> Self {
        Self {
            id,
            text,
            multiline,
            fresh: true,
        }
    }

    /// Draws the field over `bounds` in the style of the object it edits.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        dm: &DataModel,
        widget: egui::Id,
        bounds: egui::Rect,
    ) -> (Response, Outcome) {
        let mut edit = if self.multiline {
            TextEdit::multiline(&mut self.text)
        } else {
            TextEdit::singleline(&mut self.text)
        };
        if let Some(size) = dm
            .property(self.id, names::TextSize)
            .and_then(|v| v.as_f64())
            .filter(|n| *n >= 1.)
        {
            edit = edit.font(egui::FontId::proportional(size as f32));
        }
        let (tint, horizontal, vertical) = sentez_render::gui::text_style(dm, self.id);
        let edit = edit
            .frame(false)
            .margin(egui::Vec2::ZERO)
            .min_size(bounds.size())
            .text_color(tint)
            .horizontal_align(horizontal)
            .vertical_align(vertical)
            .desired_rows(1);
        let edit = match sentez_render::gui::placeholder(dm, self.id) {
            Some((hint, faded)) => edit.hint_text(egui::RichText::new(hint).color(faded)),
            None => edit,
        };
        let response = ui
            .scope(|ui| {
                ui.set_clip_rect(ui.clip_rect().intersect(bounds));
                ui.put(bounds, edit.id(widget).desired_width(bounds.width()))
            })
            .inner;
        let outcome = if self.fresh {
            self.fresh = false;
            response.request_focus();
            Outcome::Started
        } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            Outcome::Cancel
        } else if response.lost_focus()
            || response.clicked_elsewhere()
            || (!self.multiline && ui.input(|i| i.key_pressed(egui::Key::Enter)))
        {
            Outcome::Submit
        } else {
            Outcome::Editing
        };
        (response, outcome)
    }
}

/// The `TextBox` a player is typing in, if any. Every client of a running game keeps one.
#[derive(Default)]
pub struct TextBoxInput {
    field: Option<Active>,
}

struct Active {
    field: Field,
    /// `Text` as last written to the model.
    written: String,
}

impl Active {
    /// Takes over `Text` a script rewrote, so the next keystroke builds on it.
    fn follow(&mut self, dm: &DataModel) {
        let Some(Variant::String(text)) = dm.property(self.field.id, names::Text) else {
            return;
        };
        if text != self.written {
            self.field.text.clone_from(&text);
            self.written = text;
        }
    }
}

/// The field a click opens; `None` for anything but an editable `TextBox`.
fn open(dm: &DataModel, id: InstanceId) -> Option<Active> {
    if !dm.is_a(id, names::TextBox)
        || dm.property(id, names::TextEditable) == Some(Variant::Bool(false))
    {
        return None;
    }
    let Variant::String(written) = dm.property(id, names::Text)? else {
        return None;
    };
    let multiline = dm.property(id, names::MultiLine) == Some(Variant::Bool(true));
    let text = if dm.property(id, names::ClearTextOnFocus) == Some(Variant::Bool(true)) {
        String::new()
    } else {
        written.clone()
    };
    Some(Active {
        field: Field::new(id, text, multiline),
        written,
    })
}

impl TextBoxInput {
    /// Forgets the field without telling any script; the game it belonged to is gone.
    pub fn clear(&mut self) {
        self.field = None;
    }

    /// Opens a clicked `TextBox`, paints the GUI and keeps the focused field in step with the
    /// model. Returns whether a field took part in this frame.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        resp: &Response,
        rt: &LuauRuntime,
        items: &[Element],
        painter: &Painter,
    ) -> bool {
        let rect = resp.rect;
        let clicked = resp
            .clicked()
            .then_some(resp.interact_pointer_pos())
            .flatten()
            .and_then(|p| {
                let v = p - rect.min;
                Targets::new(&rt.data_model().borrow(), items)
                    .text_box(sentez_types::Vector2::new(v.x, v.y))
            });
        if let Some(id) = clicked {
            if self.field.as_ref().is_none_or(|a| a.field.id != id) {
                if let Some(previous) = self.field.take() {
                    rt.text_box_focus(previous.field.id, false, false);
                }
                self.field = open(&rt.data_model().borrow(), id);
                if self.field.is_some() {
                    rt.text_box_focus(id, true, false);
                }
            }
        }
        let current = self.field.as_ref().map(|a| a.field.id);
        sentez_render::gui::paint_editable(
            painter,
            rect,
            &rt.data_model().borrow(),
            items,
            current,
        );
        let Some(active) = &mut self.field else {
            return false;
        };
        let id = active.field.id;
        active.follow(&rt.data_model().borrow());
        let bounds = items.iter().find(|e| e.id == id).map(|e| {
            screen(e.rect, rect.min)
                .intersect(screen(e.clip, rect.min))
                .intersect(rect)
        });
        let mut done = true;
        if let Some(bounds) = bounds.filter(|r| r.is_positive()) {
            let widget = ui.id().with((id, "text_box"));
            let (_, outcome) = active
                .field
                .show(ui, &rt.data_model().borrow(), widget, bounds);
            if active.field.text != active.written {
                let _ = rt.data_model().borrow_mut().set_property(
                    id,
                    names::Text,
                    Variant::String(active.field.text.clone()),
                );
                active.written.clone_from(&active.field.text);
            }
            done =
                matches!(outcome, Outcome::Submit | Outcome::Cancel) || !window_focused(ui.ctx());
        }
        if done {
            let enter = !active.field.multiline && ui.input(|i| i.key_pressed(egui::Key::Enter));
            rt.text_box_focus(id, false, enter);
            self.field = None;
        }
        true
    }
}

fn window_focused(ctx: &Context) -> bool {
    ctx.input(|i| i.focused)
}

fn screen(r: sentez_types::Rect, origin: egui::Pos2) -> egui::Rect {
    egui::Rect::from_min_max(
        origin + egui::vec2(r.min.x, r.min.y),
        origin + egui::vec2(r.max.x, r.max.y),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_respects_editability_and_clear_on_focus() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let id = dm.create(names::TextBox).unwrap();
        assert!(open(&dm, id).unwrap().field.text.is_empty());
        dm.set_property(id, names::ClearTextOnFocus, Variant::Bool(false))
            .unwrap();
        assert_eq!(open(&dm, id).unwrap().field.text, "TextBox");
        dm.set_property(id, names::TextEditable, Variant::Bool(false))
            .unwrap();
        assert!(open(&dm, id).is_none());
    }
}

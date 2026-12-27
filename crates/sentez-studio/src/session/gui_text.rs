//! The GUI text being typed in the viewport. The session owns it so that Play and Save include it.

use super::*;
use sentez_runtime::play::text_box::Field;
use sentez_types::names;

pub(crate) struct GuiText {
    pub(crate) id: InstanceId,
    pub(crate) epoch: u64,
    /// `Text` in the model when editing began, or at the last commit.
    pub(crate) original: String,
    pub(crate) select_all: bool,
    pub(crate) field: Field,
}

impl GuiText {
    /// Ends the edit, writing the text unless it was cancelled or the model moved on.
    pub(crate) fn finish(mut self, s: &mut EditorSession, save: bool) {
        if save {
            self.write(s);
        }
    }

    fn write(&mut self, s: &mut EditorSession) {
        if self.epoch != s.documents.epoch || self.field.text == self.original {
            return;
        }
        let current = s.dm.borrow().property(self.id, names::Text);
        if current == Some(Variant::String(self.original.clone())) {
            s.set_property(
                self.id,
                names::Text,
                Variant::String(self.field.text.clone()),
            );
            self.original.clone_from(&self.field.text);
        }
    }
}

impl EditorSession {
    /// Writes the open text edit to the model; the field stays open.
    pub(crate) fn commit_gui_text(&mut self) {
        if let Some(mut draft) = self.gui_text.take() {
            draft.write(self);
            self.gui_text = Some(draft);
        }
    }
}

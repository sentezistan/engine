//! Writes editor changes to the script and follows undo history.

use super::*;

/// Writes the buffer to the script as its own undo step.
pub(super) fn commit(s: &mut EditorSession, id: InstanceId, st: &mut EditorState, label: &str) {
    st.text = st.buf.text();
    let text = st.text.clone();
    if let Err(e) = s.edit(label, None, |dm| {
        dm.set_property(id, sentez_types::names::Source, Variant::String(text))
    }) {
        s.error(e.to_string());
    }
    st.reanalyze();
    st.reveal = true;
}

/// After undo or redo, shows the restored text with the caret at the end of the change.
pub(super) fn follow_history(s: &EditorSession, id: InstanceId, st: &mut EditorState) {
    let text = source_of(s, id);
    if text == st.text {
        return;
    }
    let new: Vec<char> = text.chars().collect();
    let old = &st.buf.chars;
    let prefix = old.iter().zip(&new).take_while(|(a, b)| a == b).count();
    let limit = old.len().min(new.len()) - prefix;
    let suffix = old
        .iter()
        .rev()
        .zip(new.iter().rev())
        .take(limit)
        .take_while(|(a, b)| a == b)
        .count();
    let caret = new.len() - suffix;
    st.buf.set_text(&text);
    st.buf.cursors = vec![Cursor::at(caret)];
    st.text = text;
    st.completion = None;
    st.reanalyze();
}

pub(super) fn sync_source(s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    let text_now = st.buf.text();
    if text_now != st.text {
        st.text = text_now.clone();
        s.set_property(id, sentez_types::names::Source, Variant::String(text_now));
        st.reanalyze();
    }
}

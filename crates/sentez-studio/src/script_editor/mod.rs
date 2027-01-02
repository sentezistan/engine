//! Script tab: Luau editor with highlighting, folding, multi-cursor editing, find / replace,
//! autocomplete, signature help, hover documentation and diagnostics. Source edits go through
//! `EditorSession::set_property`, so they are undoable and reach the instance immediately.

mod actions;
mod analysis;
#[cfg(test)]
mod behaviour_tests;
mod blocks;
mod buffer;
mod completion;
mod find;
mod fold;
mod hover;
mod infer;
mod input;
mod lexer;
mod members;
mod popup;
mod signature;
mod snippet;
mod view;
pub(crate) use view::snippet as highlight_snippet;

use crate::config;
use crate::session::EditorSession;
use crate::ui::{rgb, widgets};
use analysis::{analyze, Analysis, Severity};
use buffer::{Buffer, Cursor};
use egui::{pos2, vec2, EventFilter, FontId, Id, Pos2, Rect, Sense, TextEdit, Ui};
use find::FindState;
use input::CompletionKey;
use popup::CompletionState;
use sentez_types::{InstanceId, Variant};
use std::collections::BTreeSet;
use view::Metrics;
mod project_search;
use project_search::*;
mod find_bar;
use find_bar::*;
mod commit;
use commit::*;
mod code_area;
use code_area::*;

#[derive(Clone)]
struct EditorState {
    buf: Buffer,
    analysis: Analysis,
    text: String,
    analyzed: bool,
    folded: BTreeSet<usize>,
    find: FindState,
    completion: Option<CompletionState>,
    reveal: bool,
    stops: Option<snippet::Stops>,
}

impl Default for EditorState {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorState {
    fn new() -> Self {
        Self {
            buf: Buffer::new(""),
            analysis: Analysis::default(),
            text: String::new(),
            analyzed: false,
            folded: BTreeSet::new(),
            find: FindState::default(),
            completion: None,
            reveal: false,
            stops: None,
        }
    }

    fn reanalyze(&mut self) {
        self.analysis = analyze(&self.text, &sentez_reflection::embedded());
        self.analyzed = true;
        let n = self.analysis.folds.len();
        self.folded.retain(|l| {
            self.analysis
                .folds
                .iter()
                .take(n)
                .any(|f| f.start_line == *l)
        });
    }
}

pub(crate) fn source_of(s: &EditorSession, id: InstanceId) -> String {
    match s.dm.borrow().property(id, sentez_types::names::Source) {
        Some(Variant::String(t)) => t,
        _ => String::new(),
    }
}

pub fn show(ui: &mut Ui, s: &mut EditorSession, id: InstanceId) {
    let key = Id::new(("script_editor", id, s.documents.epoch));
    if s.documents.keyboard == Some(id) {
        ui.memory_mut(|m| m.request_focus(key));
        s.documents.keyboard = None;
    }
    let mut st: EditorState = ui.data_mut(|d| d.remove_temp(key)).unwrap_or_default();
    let source = source_of(s, id);
    s.documents
        .baseline
        .entry(id)
        .or_insert_with(|| source.clone());
    let fresh = !st.analyzed;
    if source != st.text || !st.analyzed {
        st.completion = None;
        st.buf.set_text(&source);
        st.text = source;
        st.reanalyze();
    }
    if fresh {
        if let Some(view) = s.documents.views.get(&id) {
            st.buf.cursors = vec![Cursor::at(view.caret.min(st.text.chars().count()))];
        }
    }
    if let Some(find) = ui.data_mut(|d| d.remove_temp::<FindState>(carried_find(id))) {
        st.find = find;
    }
    if let Some((target, line)) = s.goto_line {
        if target == id {
            s.goto_line = None;
            let pos = st.buf.line_start_of(line.saturating_sub(1));
            st.buf.cursors = vec![Cursor::at(pos)];
            st.folded.clear();
            st.reveal = true;
            ui.memory_mut(|m| m.request_focus(key));
        }
    }
    find_bar(ui, s, id, &mut st);
    code_area(ui, s, id, &mut st, key);
    if let Some(c) = st.buf.cursors.first() {
        s.documents.views.entry(id).or_default().caret = c.head;
    }
    ui.data_mut(|d| d.insert_temp(key, st));
}

#[cfg(test)]
mod tests;

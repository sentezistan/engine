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
mod view;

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

fn project_hits(s: &EditorSession, re: &regex::Regex) -> Vec<(InstanceId, usize, String)> {
    let dm = s.dm.borrow();
    let mut hits = Vec::new();
    for id in dm.descendants(dm.root()) {
        if !dm.is_a(id, sentez_types::names::LuaSourceContainer) {
            continue;
        }
        let text = source_of(s, id);
        let mut last = 0;
        let mut line = 1;
        for m in re.find_iter(&text) {
            line += text[last..m.start()].matches('\n').count();
            last = m.start();
            if hits.last().is_some_and(|(i, l, _)| *i == id && *l == line) {
                continue;
            }
            hits.push((id, line, dm.full_name(id)));
        }
    }
    hits
}

fn project_matches(ui: &mut Ui, s: &mut EditorSession, re: &regex::Regex) {
    let hits = project_hits(s, re);
    egui::ScrollArea::vertical()
        .max_height(config::script_editor().find.results_height)
        .show_rows(ui, ui.spacing().interact_size.y, hits.len(), |ui, rows| {
            for i in rows {
                let (id, line, name) = &hits[i];
                if ui.link(format!("{name}:{line}")).clicked() {
                    s.open_script(*id);
                    s.goto_line = Some((*id, *line));
                }
            }
        });
}

fn find_bar(ui: &mut Ui, s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    if !st.find.open {
        return;
    }
    let c = &config::theme().colors;
    egui::Frame::none()
        .fill(rgb(c.panel_alt))
        .inner_margin(config::script_editor().find.margin)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(
                    TextEdit::singleline(&mut st.find.query)
                        .hint_text(config::ui_text().script_editor.find_hint.as_str())
                        .desired_width(config::script_editor().find.field_width),
                );
                if st.find.focus {
                    r.request_focus();
                    st.find.focus = false;
                }
                let labels = &config::script_editor().find;
                ui.toggle_value(&mut st.find.regex, labels.regex.as_str());
                ui.toggle_value(&mut st.find.project, labels.project.as_str());
                let found = st.find.matches(&st.buf.chars);
                ui.toggle_value(&mut st.find.case_sensitive, "Aa")
                    .on_hover_text(config::ui_text().script_editor.match_case.as_str());
                ui.toggle_value(
                    &mut st.find.whole_word,
                    config::ui_text().script_editor.whole_word_label.as_str(),
                )
                .on_hover_text(config::ui_text().script_editor.whole_word.as_str());
                if widgets::icon_button(
                    ui,
                    "chevron-up",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.previous_match.as_str(),
                )
                .clicked()
                {
                    find_step(st, false);
                }
                if widgets::icon_button(
                    ui,
                    "chevron-down",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.next_match.as_str(),
                )
                .clicked()
                {
                    find_step(st, true);
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let back = ui.input(|i| i.modifiers.shift);
                    find_step(st, !back);
                    r.request_focus();
                }
                ui.label(if found.is_empty() {
                    config::ui_text().script_editor.no_results.clone()
                } else {
                    format!("{} matches", found.len())
                });
                ui.toggle_value(&mut st.find.replace, "Replace").clicked();
                if widgets::icon_button(
                    ui,
                    "x",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.close.as_str(),
                )
                .clicked()
                    || (r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)))
                {
                    st.find.open = false;
                }
            });
            if !st.find.query.is_empty() {
                match st.find.pattern() {
                    Err(e) => {
                        ui.colored_label(
                            crate::ui::rgb(config::theme().colors.error),
                            e.to_string(),
                        );
                    }
                    Ok(re) if st.find.project => project_matches(ui, s, &re),
                    _ => {}
                }
            }
            if st.find.replace {
                ui.horizontal(|ui| {
                    ui.add(
                        TextEdit::singleline(&mut st.find.with)
                            .hint_text(config::ui_text().script_editor.replace_hint.as_str())
                            .desired_width(config::script_editor().find.field_width),
                    );
                    if ui.button("Replace").clicked() && replace_current(st) {
                        commit(
                            s,
                            id,
                            st,
                            config::ui_text().script_editor.replace_all.as_str(),
                        );
                    }
                    if ui
                        .button(config::ui_text().script_editor.replace_all.as_str())
                        .clicked()
                    {
                        let Some(text) = st.find.replaced(&st.buf.chars) else {
                            return;
                        };
                        st.buf.set_text(&text);
                        commit(
                            s,
                            id,
                            st,
                            config::ui_text().script_editor.replace_all.as_str(),
                        );
                    }
                });
            }
        });
}

/// Selects the next or previous match from the caret, wrapping around.
fn find_step(st: &mut EditorState, forward: bool) {
    let found = st.find.matches(&st.buf.chars);
    let head = st.buf.cursors[0].range();
    let from = if forward { head.1 } else { head.0 };
    if let Some(i) = find::next_from(&found, from, forward) {
        st.find.current = i;
        st.buf.cursors = vec![Cursor {
            anchor: found[i].0,
            head: found[i].1,
        }];
        st.reveal = true;
    }
}

/// Replaces the selected match and moves to the next one; with no match selected it only moves.
fn replace_current(st: &mut EditorState) -> bool {
    let selected = st.buf.cursors[0].range();
    let hit = st.find.matches(&st.buf.chars).contains(&selected);
    if hit {
        let Some(with) = st.find.expanded(&st.buf.chars, selected) else {
            return false;
        };
        st.buf.replace_range(selected.0, selected.1, &with);
    }
    find_step(st, true);
    hit
}

/// Writes the buffer to the script as its own undo step.
fn commit(s: &mut EditorSession, id: InstanceId, st: &mut EditorState, label: &str) {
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
fn follow_history(s: &EditorSession, id: InstanceId, st: &mut EditorState) {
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

fn sync_source(s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    let text_now = st.buf.text();
    if text_now != st.text {
        st.text = text_now.clone();
        s.set_property(id, sentez_types::names::Source, Variant::String(text_now));
        st.reanalyze();
    }
}
fn code_area(ui: &mut Ui, s: &mut EditorSession, id: InstanceId, st: &mut EditorState, key: Id) {
    let t = config::theme();
    let syn = &config::syntax().colors;
    let font = FontId::monospace(t.metrics.code_font_size);
    let line_h = ui.fonts(|f| f.row_height(&font)) + config::script_editor().layout.line_extra;
    let char_w = ui.fonts(|f| f.glyph_width(&font, '0'));
    let focused = ui.memory(|m| m.has_focus(key));
    let page = ((ui.available_height() / line_h) as usize).max(1);

    sync_source(s, id, st);
    let mut reveal_input = false;
    if focused {
        for event in ui.input(|i| i.events.clone()) {
            let mut out = input::handle(ui, &mut st.buf, st.completion.is_some(), page, event);
            if out.undo || out.redo {
                if out.undo {
                    s.undo();
                } else {
                    s.redo();
                }
                follow_history(s, id, st);
                out.moved = true;
            }
            if let Some(forward) = out.find_step {
                find_step(st, forward);
            }
            if let Some(replace) = out.open_find.take() {
                st.find.open = true;
                st.find.replace = replace;
                st.find.focus = true;
                let (a, b) = st.buf.cursors[0].range();
                if a != b && st.buf.line_of(a) == st.buf.line_of(b) {
                    st.find.query = st.buf.chars[a..b].iter().collect();
                }
            }
            if let Some(fold_it) = out.fold {
                let line = st.buf.line_of(st.buf.cursors[0].head);
                let target = st
                    .analysis
                    .folds
                    .iter()
                    .filter(|f| f.start_line <= line && line <= f.end_line)
                    .max_by_key(|f| f.start_line)
                    .map(|f| f.start_line);
                if let Some(l) = target {
                    if fold_it {
                        st.folded.insert(l);
                    } else {
                        st.folded.remove(&l);
                    }
                }
            }
            let db = sentez_reflection::embedded();
            match out.completion_key.take() {
                Some(CompletionKey::Close) => st.completion = None,
                Some(k) => {
                    if let Some(c) = st.completion.as_mut() {
                        let n = c.completion.items.len().max(1);
                        match k {
                            CompletionKey::Up => c.selected = (c.selected + n - 1) % n,
                            CompletionKey::Down => c.selected = (c.selected + 1) % n,
                            _ => {}
                        }
                    }
                    if k == CompletionKey::Accept {
                        if let Some(c) = st.completion.take() {
                            accept(s, id, st, &c, c.selected);
                            out.edited = true;
                        }
                    }
                }
                None => {}
            }
            if out.edited {
                sync_source(s, id, st);
            }
            if out.edited || out.moved || out.forced_completion {
                let caret = st.buf.cursors.last().map_or(0, |c| c.head);
                let previous = st
                    .completion
                    .as_ref()
                    .filter(|c| c.selected != 0)
                    .and_then(|c| c.completion.items.get(c.selected));
                let want = out.forced_completion
                    || out.typed_trigger
                    || (st.completion.is_some() && out.edited);
                st.completion = if want && st.buf.cursors.len() == 1 {
                    completion::complete(&st.analysis, caret, &db, out.forced_completion).map(|c| {
                        CompletionState {
                            selected: previous
                                .and_then(|p| c.items.iter().position(|i| i.label == p.label))
                                .unwrap_or_default(),
                            completion: c,
                        }
                    })
                } else {
                    None
                };
            }

            reveal_input |= out.edited || out.moved;
        }
    }
    let db = sentez_reflection::embedded();
    let caret = st
        .buf
        .cursors
        .last()
        .map_or(0, |c| c.head)
        .min(st.buf.chars.len());
    if reveal_input {
        st.reveal = true;
        let line = st.buf.line_of(caret);
        let hidden: Vec<usize> = st
            .analysis
            .folds
            .iter()
            .filter(|f| f.start_line < line && line <= f.end_line)
            .map(|f| f.start_line)
            .collect();
        for h in hidden {
            st.folded.remove(&h);
        }
    }
    let total = st.buf.line_count();
    let starts = view::line_starts(&st.buf.chars);
    let visible = view::visible_lines(&st.analysis, &st.folded, total);
    let digits = total.to_string().len().max(2);
    let m = Metrics {
        font: font.clone(),
        line_h,
        char_w,
        gutter_w: digits as f32 * char_w + config::script_editor().layout.gutter_pad,
    };
    let max_len = starts
        .iter()
        .enumerate()
        .map(|(i, s)| starts.get(i + 1).map_or(st.buf.chars.len(), |n| n - 1) - s)
        .max()
        .unwrap_or(0);
    let found = if st.find.open {
        st.find.matches(&st.buf.chars)
    } else {
        Vec::new()
    };
    let avail = ui.available_rect_before_wrap();
    let content_w =
        (m.gutter_w + max_len as f32 * char_w + config::script_editor().layout.content_width_pad)
            .max(avail.width());
    let content_h =
        visible.len() as f32 * line_h + config::script_editor().layout.content_height_pad;
    let time = ui.input(|i| i.time);
    let mut caret_screen: Option<Pos2> = None;
    let mut picked: Option<usize> = None;
    let mut hover: Option<String> = None;
    let mut reveal = std::mem::take(&mut st.reveal);
    let mut acts: Vec<Act> = Vec::new();

    let offset = s.documents.views.entry(id).or_default().scroll;
    let scroll = egui::ScrollArea::both()
        .id_salt(key.with("scroll"))
        .scroll_offset(offset.into())
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                vec2(content_w, content_h.max(viewport.height())),
                Sense::hover(),
            );
            let resp = ui.interact(rect, key, Sense::click_and_drag());
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    key,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: true,
                        escape: false,
                    },
                )
            });
            let frame = view::Frame {
                a: &st.analysis,
                buf: &st.buf,
                m: &m,
                origin: rect.min,
                visible: &visible,
                starts: &starts,
                folded: &st.folded,
                found: &found,
                focused,
                time,
            };
            let first_row = (viewport.min.y / line_h).floor().max(0.0) as usize;
            let last_row = ((viewport.max.y / line_h).ceil() as usize + 1).min(visible.len());
            let painter = ui.painter_at(ui.clip_rect());
            painter.rect_filled(ui.clip_rect(), 0.0, rgb(config::theme().colors.panel_dark));
            frame.paint(ui, &painter, first_row..last_row, content_w);
            caret_screen = frame.pos_of(ui, caret);
            if reveal {
                if let Some(p) = caret_screen {
                    ui.scroll_to_rect(
                        Rect::from_min_size(p, vec2(char_w, line_h))
                            .expand2(vec2(config::script_editor().layout.scroll_margin_x, line_h)),
                        None,
                    );
                }
                reveal = false;
            }
            let index_at = |ui: &Ui, pos: Pos2| -> Option<(usize, bool)> {
                let row = ((pos.y - rect.min.y) / line_h).floor();
                if row < 0.0 {
                    return None;
                }
                let line = *visible.get((row as usize).min(visible.len() - 1))?;
                let (ls, le) = (starts[line], frame.line_end(line));
                let x = pos.x - rect.min.x - m.gutter_w;
                let g = view::layout(ui, &st.analysis, ls, le, &font);
                let idx = ls + g.cursor_from_pos(vec2(x, 0.0)).ccursor.index.min(le - ls);
                Some((idx, x <= g.size().x + char_w))
            };
            let mods = ui.input(|i| i.modifiers);
            if let Some(pos) = resp.interact_pointer_pos() {
                let gutter = pos.x < rect.min.x + m.gutter_w;
                let line_hit = index_at(ui, pos);
                if resp.drag_started() || resp.clicked() {
                    resp.request_focus();
                    if gutter
                        && pos.x
                            > rect.min.x + m.gutter_w
                                - config::script_editor().layout.gutter_hit_inset
                    {
                        if let Some((idx, _)) = line_hit {
                            acts.push(Act::Fold(idx));
                        }
                    } else if let Some((idx, _)) = line_hit {
                        acts.push(if mods.alt {
                            Act::Add(idx)
                        } else if mods.shift {
                            Act::Extend(idx)
                        } else {
                            Act::Set(idx)
                        });
                    }
                } else if resp.dragged() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Extend(idx));
                    }
                }
                if resp.double_clicked() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Word(idx));
                    }
                }
            }
            if resp.hovered() && !resp.dragged() {
                if let Some(pos) = resp.hover_pos() {
                    if let Some((idx, inside)) = index_at(ui, pos) {
                        if inside {
                            hover = hover::hover_text(&st.analysis, idx, &db);
                        }
                    }
                }
            }
            if let Some(text) = hover.take() {
                resp.on_hover_text(text);
            }
        });

    s.documents.views.entry(id).or_default().scroll = scroll.state.offset.into();
    apply_mouse(st, acts);
    scroll_markers(ui, st, avail, total, &found, syn);
    if focused {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(
                config::script_editor().layout.caret_repaint_ms,
            ));
        if let Some(p) = caret_screen {
            if let Some(c) = st.completion.as_mut() {
                picked = popup::show_completion(ui.ctx(), p + vec2(0.0, line_h), c, &font)
                    .and_then(|it| c.completion.items.iter().position(|x| x.label == it.label));
            } else if let Some(sig) = signature::signature_at(&st.analysis, caret, &db) {
                popup::show_signature(ui.ctx(), p - vec2(0.0, 2.0), &sig, &font);
            }
        }
    }
    if let Some((i, c)) = picked.and_then(|i| st.completion.take().map(|c| (i, c))) {
        accept(s, id, st, &c, i);
    }
}

enum Act {
    Fold(usize),
    Add(usize),
    Extend(usize),
    Set(usize),
    Word(usize),
}

fn apply_mouse(st: &mut EditorState, acts: Vec<Act>) {
    for act in acts {
        st.completion = None;
        match act {
            Act::Fold(idx) => {
                let line = st.buf.line_of(idx);
                if st.analysis.folds.iter().any(|f| f.start_line == line)
                    && !st.folded.remove(&line)
                {
                    st.folded.insert(line);
                }
            }
            Act::Add(idx) => st.buf.add_cursor(idx),
            Act::Extend(idx) => {
                let last = st.buf.cursors.len() - 1;
                st.buf.cursors[last].head = idx;
            }
            Act::Set(idx) => {
                st.buf.cursors = vec![Cursor::at(idx)];
                st.completion = None;
            }
            Act::Word(idx) => {
                let (a, b) = st.buf.word_range(idx);
                st.buf.cursors = vec![Cursor { anchor: a, head: b }];
            }
        }
    }
}

fn accept(
    s: &mut EditorSession,
    id: InstanceId,
    st: &mut EditorState,
    c: &CompletionState,
    index: usize,
) {
    let Some(item) = c.completion.items.get(index) else {
        return;
    };
    let caret = st.buf.cursors[0].head;
    let end = caret
        + st.buf.chars[caret..]
            .iter()
            .take_while(|ch| ch.is_alphanumeric() || **ch == '_')
            .count();
    if item.kind == completion::ItemKind::Snippet {
        if let Some(template) = config::script_editor().snippets.get(&item.label) {
            let start = c.completion.start;
            let indent: String = st.buf.chars[..start]
                .rsplit(|ch| *ch == '\n')
                .next()
                .unwrap_or_default()
                .iter()
                .take_while(|ch| ch.is_whitespace())
                .collect();
            let body = template.replace('\n', &format!("\n{indent}"));
            let caret = body
                .chars()
                .position(|ch| ch == '|')
                .unwrap_or(body.chars().count());
            st.buf.replace_range(start, end, &body.replacen('|', "", 1));
            st.buf.cursors = vec![Cursor::at(start + caret)];
        }
    } else {
        st.buf.replace_range(c.completion.start, end, &item.label);
    }
    let callable = matches!(
        item.kind,
        completion::ItemKind::Function | completion::ItemKind::Method
    );
    let next = st.buf.chars.get(st.buf.cursors[0].head).copied();
    if callable
        && config::script_editor().editing.auto_parentheses
        && !matches!(next, Some('(' | '"' | '\'' | '{'))
    {
        let at = st.buf.cursors[0].head;
        st.buf.replace_range(at, at, "()");
        if !item.detail.contains("()") {
            st.buf.cursors = vec![Cursor::at(at + 1)];
        }
    }
    commit(
        s,
        id,
        st,
        config::ui_text().script_editor.accept_completion.as_str(),
    );
}

fn scroll_markers(
    ui: &Ui,
    st: &EditorState,
    avail: Rect,
    total: usize,
    found: &[(usize, usize)],
    syn: &config::SyntaxColors,
) {
    let painter = ui.painter();
    let mark = |line: usize, color: egui::Color32, x: f32| {
        let y = avail.min.y
            + (line as f32 + config::script_editor().marks.center) / total.max(1) as f32
                * avail.height();
        painter.rect_filled(
            Rect::from_center_size(
                pos2(avail.max.x - x, y),
                vec2(
                    config::script_editor().marks.size[0],
                    config::script_editor().marks.size[1],
                ),
            ),
            0.0,
            color,
        );
    };
    for (a, _) in found {
        mark(
            st.buf.line_of(*a),
            rgb(config::script_editor().marks.match_color),
            config::script_editor().marks.match_x,
        );
    }
    for c in &st.buf.cursors {
        mark(
            st.buf.line_of(c.head),
            egui::Color32::from_gray(config::script_editor().marks.cursor_gray),
            config::script_editor().marks.cursor_x,
        );
    }
    for d in &st.analysis.diagnostics {
        mark(
            d.line,
            rgb(if d.severity == Severity::Error {
                syn.error
            } else {
                syn.warning
            }),
            config::script_editor().marks.diagnostic_x,
        );
    }
}

#[cfg(test)]
mod tests;

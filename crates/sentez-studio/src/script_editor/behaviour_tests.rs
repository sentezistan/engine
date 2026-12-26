//! Studio script editor behaviour: pairs, automatic `end`, indentation, find and replace.

use super::buffer::{Buffer, Cursor};
use super::{replace_current, EditorState};

/// `|` marks the caret.
fn buffer(marked: &str) -> Buffer {
    let at = marked.chars().position(|c| c == '|').expect("caret");
    let mut b = Buffer::new(&marked.replacen('|', "", 1));
    b.cursors = vec![Cursor::at(at)];
    b
}

fn shown(b: &Buffer) -> String {
    let mut chars = b.chars.clone();
    chars.insert(b.cursors[0].head, '|');
    chars.into_iter().collect()
}

#[track_caller]
fn enter(before: &str, after: &str) {
    let mut b = buffer(before);
    b.newline();
    assert_eq!(shown(&b), after, "enter on {before:?}");
}

#[track_caller]
fn typed(before: &str, text: &str, after: &str) {
    let mut b = buffer(before);
    text.chars().for_each(|c| b.type_char(c));
    assert_eq!(shown(&b), after, "{text:?} on {before:?}");
}

#[test]
fn enter_closes_an_open_block_with_end_or_until() {
    enter("if x then|", "if x then\n\t|\nend");
    enter("while true do|", "while true do\n\t|\nend");
    enter("local function f(a)|", "local function f(a)\n\t|\nend");
    enter("repeat|", "repeat\n\t|\nuntil ");
    enter(
        "p.Touched:Connect(function(hit)|)",
        "p.Touched:Connect(function(hit)\n\t|\nend)",
    );
    enter("task.spawn(function()|", "task.spawn(function()\n\t|\nend)");
    enter(
        "function f()\n\tif x then|\nend",
        "function f()\n\tif x then\n\t\t|\n\tend\nend",
    );
}

#[test]
fn enter_adds_no_end_when_the_block_is_already_closed() {
    enter("if x then|\nend", "if x then\n\t|\nend");
    enter(
        "if x then|\n\tprint()\nend",
        "if x then\n\t|\n\tprint()\nend",
    );
    enter("local v = if a then|", "local v = if a then\n|");
    enter(
        "if x then\n\ty()\nelse|\nend",
        "if x then\n\ty()\nelse\n\t|\nend",
    );
    enter("-- do|", "-- do\n|");
    enter("print(\"then\")|", "print(\"then\")\n|");
}

#[test]
fn indentation_follows_the_script_and_cleans_empty_lines() {
    enter("local t = {|}", "local t = {\n\t|\n}");
    enter(
        "do\n    local a = {|}\nend",
        "do\n    local a = {\n        |\n    }\nend",
    );
    enter("do\n\t|\nend", "do\n\n\t|\nend");
    typed("if x then\n\ty()\n\t|", "end", "if x then\n\ty()\nend|");
    typed("if x then\n\ty()\n\t|", "else", "if x then\n\ty()\nelse|");
    typed("repeat\n\t|", "until", "repeat\nuntil|");
    typed("local t = {\n\ta,\n\t|", "}", "local t = {\n\ta,\n}|");
    typed("local |", "send", "local send|");
}

#[test]
fn pairs_close_wrap_skip_and_delete() {
    typed("|", "(", "(|)");
    typed("f(|)", ")", "f()|");
    typed("x = |", "\"", "x = \"|\"");
    typed("x = \"a|\"", "\"", "x = \"a\"|");
    typed("x = |", "`", "x = `|`");
    typed("x = `a|`", "{", "x = `a{|}`");
    typed("-- don|", "'", "-- don'|");
    typed("-- |", "(", "-- (|");
    typed("x = \"a |\"", "'", "x = \"a '|\"");
    typed("x = \"a |\"", "[", "x = \"a [|\"");
    typed("|", "[[", "[[|]]");
    let mut b = buffer("f(|)");
    b.backspace();
    assert_eq!(shown(&b), "f|");
    let mut b = Buffer::new("abc");
    b.select_all();
    b.type_char('(');
    assert_eq!(b.text(), "(abc)");
}

#[test]
fn comments_toggle_and_lines_duplicate() {
    let mut b = Buffer::new("a\n\tb");
    b.select_all();
    b.toggle_comment();
    assert_eq!(b.text(), "-- a\n\t-- b");
    b.toggle_comment();
    assert_eq!(b.text(), "a\n\tb");
    let mut b = buffer("a\nb|\nc");
    super::actions::duplicate_lines(&mut b, true);
    assert_eq!(shown(&b), "a\nb\nb|\nc");
}

#[test]
fn replace_walks_the_matches_and_respects_whole_words() {
    let mut st = EditorState::new();
    st.buf = Buffer::new("a ab a");
    st.find.query = "a".into();
    st.find.with = "z".into();
    st.find.whole_word = true;
    assert_eq!(st.find.matches(&st.buf.chars), [(0, 1), (5, 6)]);
    assert!(!replace_current(&mut st), "the first press only selects");
    assert!(replace_current(&mut st));
    assert!(replace_current(&mut st));
    assert_eq!(st.buf.text(), "z ab z");
}

#[test]
fn snippets_and_project_navigation() {
    use super::{accept, completion::complete, project_hits, CompletionState, EditorSession};
    let mut s = EditorSession::new();
    s.insert("Script");
    let id = s.primary().unwrap();
    let mut st = EditorState::new();
    st.buf = buffer("    fnlocal|");
    st.text = st.buf.text();
    st.reanalyze();
    let completion = complete(
        &st.analysis,
        st.buf.cursors[0].head,
        s.dm.borrow().db(),
        true,
    )
    .unwrap();
    let index = completion
        .items
        .iter()
        .position(|i| i.label == "fnlocal")
        .unwrap();
    accept(
        &mut s,
        id,
        &mut st,
        &CompletionState {
            completion,
            selected: index,
        },
        index,
    );
    assert_eq!(shown(&st.buf), "    local function |()\n        \n    end");
    let tab = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    // Name, then the parameters, then the body.
    st.buf.insert("name");
    assert!(st.snippet_key(&tab));
    st.buf.insert("a, b");
    assert!(st.snippet_key(&tab));
    assert_eq!(
        shown(&st.buf),
        "    local function name(a, b)\n        |\n    end"
    );
    assert!(
        !st.snippet_key(&tab),
        "Tab indents again after the last stop"
    );
    let find = super::find::FindState {
        query: "local function ".into(),
        ..Default::default()
    };
    assert!(project_hits(&s, &find)
        .iter()
        .any(|(script, line, _)| *script == id && *line == 1));
}

#[test]
fn replace_all_is_one_undo_step_and_search_spans_scripts() {
    use super::{commit::commit, find::FindState, project_hits, source_of, EditorSession};
    let mut s = EditorSession::new();
    let mut ids = Vec::new();
    for source in ["local çiçek = 1\nprint(çiçek)", "-- ÇİÇEK\nreturn çiçek"] {
        s.insert("Script");
        let id = s.primary().unwrap();
        s.set_property(id, "Source", sentez_types::Variant::String(source.into()));
        ids.push(id);
    }
    let mut st = EditorState::new();
    st.buf = buffer("|");
    st.buf.set_text(&source_of(&s, ids[0]));
    st.find = FindState {
        query: "çiçek".into(),
        with: "gül".into(),
        ..Default::default()
    };
    let hits: Vec<_> = project_hits(&s, &st.find)
        .into_iter()
        .map(|(id, line, _)| (id, line))
        .collect();
    for hit in [(ids[0], 1), (ids[0], 2), (ids[1], 2)] {
        assert!(hits.contains(&hit), "{hits:?}");
    }
    let text = st.find.replaced(&st.buf.chars).unwrap();
    st.buf.set_text(&text);
    commit(&mut s, ids[0], &mut st, "Replace All");
    assert_eq!(source_of(&s, ids[0]), "local gül = 1\nprint(gül)");
    s.undo();
    assert_eq!(source_of(&s, ids[0]), "local çiçek = 1\nprint(çiçek)");
}

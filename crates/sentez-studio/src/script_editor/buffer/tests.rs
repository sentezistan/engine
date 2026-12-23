use super::*;

fn buf(text: &str, at: usize) -> Buffer {
    let mut b = Buffer::new(text);
    b.cursors = vec![Cursor::at(at)];
    b
}

#[test]
fn brackets_and_quotes_auto_close_and_overtype() {
    let mut b = buf("", 0);
    b.type_char('(');
    assert_eq!(b.text(), "()");
    b.type_char(')');
    assert_eq!(b.text(), "()");
    assert_eq!(b.cursors[0].head, 2);
    let mut b = buf("", 0);
    b.type_char('"');
    b.insert("hi");
    b.type_char('"');
    assert_eq!(b.text(), "\"hi\"");
    let mut b = buf("it", 2);
    b.type_char('\'');
    assert_eq!(b.text(), "it'", "no pair after a word character");
}

#[test]
fn backspace_removes_empty_pairs() {
    let mut b = buf("()", 1);
    b.backspace();
    assert_eq!(b.text(), "");
}

#[test]
fn newline_keeps_and_adds_indentation() {
    let mut b = buf("  local x = 1", 13);
    b.newline();
    assert_eq!(b.text(), "  local x = 1\n  ");
    let mut b = buf("if x then", 9);
    b.newline();
    assert_eq!(b.text(), "if x then\n    ");
    let mut b = buf("t = {}", 5);
    b.newline();
    assert_eq!(b.text(), "t = {\n    \n}");
    assert_eq!(b.cursors[0].head, 10);
}

#[test]
fn identifiers_ending_in_keywords_do_not_indent() {
    let mut b = buf("redo", 4);
    b.newline();
    assert_eq!(b.text(), "redo\n");
}

#[test]
fn comment_toggle_round_trips_over_selected_lines() {
    let mut b = buf("a\n  b\n\nc", 0);
    b.cursors = vec![Cursor { anchor: 0, head: 7 }];
    b.toggle_comment();
    assert_eq!(b.text(), "-- a\n  -- b\n\nc");
    b.toggle_comment();
    assert_eq!(b.text(), "a\n  b\n\nc");
}

#[test]
fn tab_indents_selection_and_shift_tab_outdents() {
    let mut b = buf("a\nb", 0);
    b.cursors = vec![Cursor { anchor: 0, head: 3 }];
    b.tab(false);
    assert_eq!(b.text(), "    a\n    b");
    b.tab(true);
    assert_eq!(b.text(), "a\nb");
    let mut b = buf("x", 1);
    b.tab(false);
    assert_eq!(b.text(), "x   ");
}

#[test]
fn multiple_cursors_edit_together() {
    let mut b = buf("a b c", 0);
    b.cursors = vec![Cursor::at(1), Cursor::at(3), Cursor::at(5)];
    b.insert("!");
    assert_eq!(b.text(), "a! b! c!");
    assert_eq!(
        b.cursors.iter().map(|c| c.head).collect::<Vec<_>>(),
        [2, 5, 8]
    );
    b.backspace();
    assert_eq!(b.text(), "a b c");
}

#[test]
fn ctrl_d_selects_next_occurrences() {
    let mut b = buf("foo bar foo foo", 1);
    b.select_next_occurrence();
    assert_eq!(b.cursors[0].range(), (0, 3));
    b.select_next_occurrence();
    b.select_next_occurrence();
    assert_eq!(b.cursors.len(), 3);
    b.insert("x");
    assert_eq!(b.text(), "x bar x x");
}

#[test]
fn motions_and_word_jumps() {
    let mut b = buf("hello world\nxy", 0);
    b.move_cursors(Motion::WordRight, false);
    assert_eq!(b.cursors[0].head, 6);
    b.move_cursors(Motion::Down, false);
    assert_eq!(b.cursors[0].head, 14);
    b.move_cursors(Motion::Home, true);
    assert_eq!(b.cursors[0].range(), (12, 14));
    b.move_cursors(Motion::DocStart, false);
    assert_eq!(b.cursors[0].head, 0);
}

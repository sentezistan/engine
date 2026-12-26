use super::*;
use crate::script_editor::blocks::{self, Open};

impl Buffer {
    pub(super) fn apply(&mut self, edits: Vec<Edit>) {
        let mut out: Vec<char> = Vec::with_capacity(self.chars.len());
        let mut carets = Vec::with_capacity(edits.len());
        let mut at = 0;
        for e in &edits {
            out.extend_from_slice(&self.chars[at..e.start]);
            carets.push(out.len() + e.caret);
            out.extend_from_slice(&e.text);
            at = e.end;
        }
        out.extend_from_slice(&self.chars[at..]);
        self.chars = out;
        self.cursors = carets.into_iter().map(Cursor::at).collect();
    }

    pub(super) fn per_cursor(&mut self, f: impl Fn(&Buffer, Cursor) -> Edit) {
        self.normalize();
        let edits: Vec<Edit> = self.cursors.iter().map(|c| f(self, *c)).collect();
        self.apply(edits);
    }

    pub fn insert(&mut self, s: &str) {
        let text: Vec<char> = s.chars().collect();
        self.per_cursor(|_, c| {
            let (a, b) = c.range();
            Edit {
                start: a,
                end: b,
                caret: text.len(),
                text: text.clone(),
            }
        });
    }

    pub fn type_char(&mut self, ch: char) {
        let cfg = &config::script_editor().editing;
        let is_quote = matches!(ch, '"' | '\'' | '`');
        let enabled = if is_quote {
            cfg.close_quotes
        } else {
            cfg.close_brackets
        };
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let next = b.chars.get(e).copied();
            let prev = a.checked_sub(1).and_then(|i| b.chars.get(i).copied());
            let pair = closer(ch).filter(|_| enabled);
            if a != e {
                if let Some(close) = pair {
                    let mut text = vec![ch];
                    text.extend_from_slice(&b.chars[a..e]);
                    text.push(close);
                    let caret = text.len();
                    return Edit {
                        start: a,
                        end: e,
                        text,
                        caret,
                    };
                }
            } else if (matches!(ch, ')' | ']' | '}') || is_quote)
                && next == Some(ch)
                && prev != Some('\\')
            {
                return Edit {
                    start: a,
                    end: a + 1,
                    text: vec![ch],
                    caret: 1,
                };
            } else if let Some(close) = pair {
                let boundary = next
                    .is_none_or(|n| n.is_whitespace() || ")]}".contains(n) || n == ',' || n == ';');
                let word_before = prev.is_some_and(|p| is_word(p) || p == ch);
                let plain = match blocks::in_text(&b.chars, a) {
                    None => true,
                    Some(interpolated) => interpolated && ch == '{',
                };
                let interpolation = ch == '{' && next == Some('`');
                if (boundary || interpolation) && plain && !(is_quote && word_before) {
                    return Edit {
                        start: a,
                        end: e,
                        text: vec![ch, close],
                        caret: 1,
                    };
                }
            }
            Edit {
                start: a,
                end: e,
                text: vec![ch],
                caret: 1,
            }
        });
        if cfg.format_on_type {
            self.format_closer(ch);
        }
    }

    /// Moves a line that now starts with a block closer back to its opener's indentation.
    fn format_closer(&mut self, typed: char) {
        if self.cursors.len() != 1 || !self.cursors[0].is_empty() {
            return;
        }
        let head = self.cursors[0].head;
        let start = self.line_start(head);
        let indent = self.indent_of_line(start);
        let word: String = self.chars[(start + indent.len()).min(head)..head]
            .iter()
            .collect();
        let wanted: &[Open] = match (word.as_str(), typed) {
            ("end", 'd') => &[Open::Function, Open::If, Open::Do],
            ("else", 'e') | ("elseif", 'f') => &[Open::If],
            ("until", 'l') => &[Open::Repeat],
            ("}", '}') => &[Open::Brace],
            (")", ')') => &[Open::Paren],
            _ => return,
        };
        let Some(opener) = blocks::unclosed(&self.chars[..start])
            .into_iter()
            .rev()
            .find(|o| wanted.contains(&o.kind))
        else {
            return;
        };
        let target = self.indent_of_line(opener.pos);
        if target.len() >= indent.len() {
            return;
        }
        let head = head - indent.len() + target.len();
        self.chars.splice(start..start + indent.len(), target);
        self.cursors = vec![Cursor::at(head)];
    }

    /// One indentation step: the script's own style, else the configured one.
    pub fn indent_unit(&self) -> Vec<char> {
        let cfg = &config::script_editor().editing;
        for line in self.chars.split(|c| *c == '\n') {
            let spaces = line.iter().take_while(|c| **c == ' ').count();
            if line.first() == Some(&'\t') {
                return vec!['\t'];
            }
            if spaces >= 2 && spaces < line.len() {
                return vec![' '; spaces.min(cfg.indent_width)];
            }
        }
        if cfg.use_tabs {
            vec!['\t']
        } else {
            vec![' '; cfg.indent_width]
        }
    }

    pub fn newline(&mut self) {
        let unit = self.indent_unit();
        self.per_cursor(|b, c| b.newline_edit(c, &unit));
    }

    fn newline_edit(&self, c: Cursor, unit: &[char]) -> Edit {
        let cfg = &config::script_editor().editing;
        let (a, e) = c.range();
        let start = self.line_start(a);
        let mut base = self.indent_of_line(a);
        base.truncate(a - start);
        let line_end = self.line_end(e);
        let after: String = self.chars[e..line_end].iter().collect();
        let after = after.trim();
        let before: String = self.chars[start..a].iter().collect();
        let before = before.trim();
        if cfg.clean_empty_line && a == e && before.is_empty() && after.is_empty() {
            let mut text = vec!['\n'];
            text.extend(&base);
            let caret = text.len();
            return Edit {
                start,
                end: line_end,
                text,
                caret,
            };
        }
        let open = blocks::unclosed(&self.chars[..a]);
        let on_line: Vec<_> = open.iter().filter(|o| o.pos >= start).collect();
        let words: Vec<&str> = before
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .filter(|w| !w.is_empty())
            .collect();
        let opens = !on_line.is_empty()
            || words.last() == Some(&"else")
            || (matches!(words.first(), Some(&"else" | &"elseif"))
                && words.last() == Some(&"then"));
        let mut text = vec!['\n'];
        text.extend(&base);
        if opens {
            text.extend(unit);
        }
        let caret = text.len();
        let closes_first = after.starts_with([')', ']', '}']);
        let closers_only = after.chars().all(|c| ")]} ,;".contains(c));
        let block = on_line.iter().rev().find(|o| o.kind.is_block());
        let complete = block.is_some_and(|o| match o.kind {
            Open::If => words.last() == Some(&"then"),
            Open::Do => words.last() == Some(&"do"),
            Open::Repeat => true,
            Open::Function => !on_line
                .iter()
                .any(|p| p.kind == Open::Paren && p.pos > o.pos),
            _ => false,
        });
        if cfg.auto_end && a == e && complete && closers_only && self.lacks_closer(line_end, &base)
        {
            let block = block.map(|o| (o.kind, o.pos));
            let (kind, pos) = block.unwrap_or((Open::Do, a));
            text.push('\n');
            text.extend(&base);
            match kind {
                Open::Repeat => text.extend("until ".chars()),
                _ => text.extend("end".chars()),
            }
            if after.is_empty() {
                let parens = on_line
                    .iter()
                    .filter(|o| o.kind == Open::Paren && o.pos < pos)
                    .count();
                text.extend(std::iter::repeat_n(')', parens));
            } else {
                text.extend(after.chars());
            }
            return Edit {
                start: a,
                end: line_end,
                text,
                caret,
            };
        }
        if closes_first && opens {
            text.push('\n');
            text.extend(&base);
        }
        Edit {
            start: a,
            end: e,
            text,
            caret,
        }
    }

    /// Whether the document is short of a block closer and the next line does not supply it.
    fn lacks_closer(&self, line_end: usize, base: &[char]) -> bool {
        if !blocks::unclosed(&self.chars)
            .iter()
            .any(|o| o.kind.is_block())
        {
            return false;
        }
        let mut at = line_end + 1;
        while at < self.chars.len() {
            let end = self.line_end(at);
            let line: String = self.chars[at..end].iter().collect();
            if !line.trim().is_empty() {
                let indent = self.indent_of_line(at).len();
                let closes = ["end", "until", "else"]
                    .iter()
                    .any(|w| line.trim_start().starts_with(w));
                return indent < base.len() || (indent == base.len() && !closes);
            }
            at = end + 1;
        }
        true
    }

    pub fn backspace(&mut self) {
        let unit = self.indent_unit();
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let cut = |start: usize, end: usize| Edit {
                start,
                end,
                text: vec![],
                caret: 0,
            };
            if a != e {
                return cut(a, e);
            }
            if a == 0 {
                return cut(0, 0);
            }
            if closer(b.chars[a - 1]).is_some_and(|cl| b.chars.get(a) == Some(&cl)) {
                return cut(a - 1, a + 1);
            }
            let ls = b.line_start(a);
            let col = a - ls;
            if unit[0] == ' '
                && col >= unit.len()
                && col % unit.len() == 0
                && b.chars[ls..a].iter().all(|c| *c == ' ')
            {
                return cut(a - unit.len(), a);
            }
            cut(a - 1, a)
        });
    }

    pub fn delete(&mut self) {
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let end = if a == e {
                (e + 1).min(b.chars.len())
            } else {
                e
            };
            Edit {
                start: a,
                end,
                text: vec![],
                caret: 0,
            }
        });
    }

    pub(super) fn edit_lines(
        &mut self,
        starts: Vec<usize>,
        f: impl Fn(&[char]) -> (usize, Vec<char>),
    ) {
        let edits: Vec<(usize, usize, Vec<char>)> = starts
            .iter()
            .map(|s| {
                let e = self.line_end(*s);
                let (remove, insert) = f(&self.chars[*s..e]);
                (*s, *s + remove, insert)
            })
            .collect();
        let map = |pos: usize| {
            let mut delta: isize = 0;
            for (s, e, ins) in &edits {
                if pos < *s {
                    break;
                }
                if pos >= *e {
                    delta += ins.len() as isize - (*e - *s) as isize;
                } else {
                    return (*s as isize + delta + ins.len() as isize) as usize;
                }
            }
            (pos as isize + delta) as usize
        };
        let cursors: Vec<Cursor> = self
            .cursors
            .iter()
            .map(|c| Cursor {
                anchor: map(c.anchor),
                head: map(c.head),
            })
            .collect();
        let mut out = Vec::with_capacity(self.chars.len());
        let mut at = 0;
        for (s, e, ins) in &edits {
            out.extend_from_slice(&self.chars[at..*s]);
            out.extend_from_slice(ins);
            at = *e;
        }
        out.extend_from_slice(&self.chars[at..]);
        self.chars = out;
        self.cursors = cursors;
    }

    pub fn tab(&mut self, outdent: bool) {
        let multi = self
            .cursors
            .iter()
            .any(|c| !c.is_empty() && self.line_of(c.range().0) != self.line_of(c.range().1));
        let unit = self.indent_unit();
        if outdent || multi {
            let starts = self.lines_touched();
            if outdent {
                self.edit_lines(starts, |line| {
                    let n = line
                        .iter()
                        .take(config::script_editor().editing.indent_width)
                        .take_while(|c| **c == ' ')
                        .count();
                    let n = if n == 0 && line.first() == Some(&'\t') {
                        1
                    } else {
                        n
                    };
                    (n, vec![])
                });
            } else {
                self.edit_lines(starts, |_| (0, unit.clone()));
            }
        } else {
            self.per_cursor(|b, c| {
                let (a, e) = c.range();
                let col = a - b.line_start(a);
                let text = if unit[0] == '\t' {
                    unit.clone()
                } else {
                    vec![' '; unit.len() - col % unit.len()]
                };
                let caret = text.len();
                Edit {
                    start: a,
                    end: e,
                    text,
                    caret,
                }
            });
        }
    }

    pub fn toggle_comment(&mut self) {
        let starts = self.lines_touched();
        let all = starts.iter().all(|s| {
            let e = self.line_end(*s);
            let line: String = self.chars[*s..e].iter().collect();
            line.trim().is_empty() || line.trim_start().starts_with("--")
        });
        if all {
            self.edit_lines(starts, |line| {
                let ws = line.iter().take_while(|c| c.is_whitespace()).count();
                if line.get(ws) == Some(&'-') && line.get(ws + 1) == Some(&'-') {
                    let strip = if line.get(ws + 2) == Some(&' ') {
                        "-- ".len()
                    } else {
                        "--".len()
                    };
                    let mut keep: Vec<char> = line[..ws].to_vec();
                    keep.extend_from_slice(&line[ws + strip..]);
                    (line.len(), keep)
                } else {
                    (0, vec![])
                }
            });
        } else {
            self.edit_lines(starts, |line| {
                if line.iter().all(|c| c.is_whitespace()) {
                    return (0, vec![]);
                }
                let ws = line.iter().take_while(|c| c.is_whitespace()).count();
                let mut text: Vec<char> = line[..ws].to_vec();
                text.extend("-- ".chars());
                text.extend_from_slice(&line[ws..]);
                (line.len(), text)
            });
        }
    }

    pub fn replace_range(&mut self, a: usize, b: usize, with: &str) {
        let mut chars = self.chars[..a].to_vec();
        chars.extend(with.chars());
        chars.extend_from_slice(&self.chars[b..]);
        self.chars = chars;
        self.cursors = vec![Cursor::at(a + with.chars().count())];
    }
}

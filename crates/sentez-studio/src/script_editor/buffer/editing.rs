use super::*;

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
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let next = b.chars.get(e).copied();
            let prev = if a > 0 {
                b.chars.get(a - 1).copied()
            } else {
                None
            };
            let is_quote = ch == '"' || ch == '\'';
            if a != e {
                if let Some(close) = closer(ch) {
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
            } else if (ch == ')' || ch == ']' || ch == '}' || is_quote) && next == Some(ch) {
                return Edit {
                    start: a,
                    end: a + 1,
                    text: vec![ch],
                    caret: 1,
                };
            } else if let Some(close) = closer(ch) {
                let boundary = next
                    .is_none_or(|n| n.is_whitespace() || ")]}".contains(n) || n == ',' || n == ';');
                let word_before = prev.is_some_and(|p| is_word(p) || p == ch);
                if boundary && !(is_quote && word_before) {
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
    }

    pub fn newline(&mut self) {
        let openers = &config::script_types().indent_openers;
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            let mut indent = b.indent_of_line(a);
            let before: String = b.chars[b.line_start(a)..a].iter().collect();
            let trimmed = before.trim_end();
            let opens = openers.iter().any(|o| {
                trimmed.ends_with(o.as_str())
                    && (!o.chars().all(is_word)
                        || !trimmed[..trimmed.len() - o.len()].ends_with(is_word))
            }) || (trimmed.contains("function") && trimmed.ends_with(')'));
            let between = a > 0
                && matches!(
                    (b.chars[a - 1], b.chars.get(e)),
                    ('{', Some('}')) | ('(', Some(')')) | ('[', Some(']'))
                );
            let mut text = vec!['\n'];
            text.extend(&indent);
            if opens {
                text.extend(INDENT.chars());
            }
            let caret = text.len();
            if between {
                text.push('\n');
                text.append(&mut indent);
            }
            Edit {
                start: a,
                end: e,
                text,
                caret,
            }
        });
    }

    pub fn backspace(&mut self) {
        self.per_cursor(|b, c| {
            let (a, e) = c.range();
            if a != e {
                return Edit {
                    start: a,
                    end: e,
                    text: vec![],
                    caret: 0,
                };
            }
            if a == 0 {
                return Edit {
                    start: 0,
                    end: 0,
                    text: vec![],
                    caret: 0,
                };
            }
            let pair = closer(b.chars[a - 1]).is_some_and(|cl| b.chars.get(a) == Some(&cl));
            if pair {
                return Edit {
                    start: a - 1,
                    end: a + 1,
                    text: vec![],
                    caret: 0,
                };
            }
            let ls = b.line_start(a);
            let col = a - ls;
            if col >= INDENT.len()
                && col % INDENT.len() == 0
                && b.chars[ls..a].iter().all(|c| *c == ' ')
            {
                return Edit {
                    start: a - INDENT.len(),
                    end: a,
                    text: vec![],
                    caret: 0,
                };
            }
            Edit {
                start: a - 1,
                end: a,
                text: vec![],
                caret: 0,
            }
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
        if outdent || multi {
            let starts = self.lines_touched();
            if outdent {
                self.edit_lines(starts, |line| {
                    let n = line
                        .iter()
                        .take(INDENT.len())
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
                self.edit_lines(starts, |_| (0, INDENT.chars().collect()));
            }
        } else {
            self.per_cursor(|b, c| {
                let (a, e) = c.range();
                let col = a - b.line_start(a);
                let n = INDENT.len() - col % INDENT.len();
                Edit {
                    start: a,
                    end: e,
                    text: vec![' '; n],
                    caret: n,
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

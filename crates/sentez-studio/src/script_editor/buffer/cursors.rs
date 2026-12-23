use super::*;

impl Buffer {
    pub fn normalize(&mut self) {
        self.cursors.sort_by_key(|c| c.range());
        let mut out: Vec<Cursor> = Vec::new();
        for c in self.cursors.drain(..) {
            match out.last_mut() {
                Some(last)
                    if c.range().0 < last.range().1
                        || (c.range().0 == last.range().1 && c.is_empty() && last.is_empty()) =>
                {
                    let (a, b) = (last.range().0, last.range().1.max(c.range().1));
                    *last = Cursor { anchor: a, head: b };
                }
                _ => out.push(c),
            }
        }
        self.cursors = out;
    }

    pub fn selected_text(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        for c in &self.cursors {
            let (a, b) = c.range();
            if a != b {
                parts.push(self.chars[a..b].iter().collect());
            }
        }
        if parts.is_empty() {
            let c = self.cursors[0];
            let (s, e) = (self.line_start(c.head), self.line_end(c.head));
            return format!("{}\n", self.chars[s..e].iter().collect::<String>());
        }
        parts.join("\n")
    }

    pub fn move_cursors(&mut self, motion: Motion, extend: bool) {
        for i in 0..self.cursors.len() {
            let c = self.cursors[i];
            let (a, b) = c.range();
            let head = c.head;
            let collapse = !extend && a != b && matches!(motion, Motion::Left | Motion::Right);
            let target = if collapse {
                if motion == Motion::Left {
                    a
                } else {
                    b
                }
            } else {
                self.target(head, motion)
            };
            self.cursors[i] = if extend {
                Cursor {
                    anchor: c.anchor,
                    head: target,
                }
            } else {
                Cursor::at(target)
            };
        }
        self.normalize();
    }

    pub(super) fn target(&self, head: usize, motion: Motion) -> usize {
        let n = self.chars.len();
        let col = head - self.line_start(head);
        match motion {
            Motion::Left => head.saturating_sub(1),
            Motion::Right => (head + 1).min(n),
            Motion::Up | Motion::PageUp(_) => {
                let lines = if let Motion::PageUp(k) = motion { k } else { 1 };
                let mut p = head;
                for _ in 0..lines {
                    let ls = self.line_start(p);
                    if ls == 0 {
                        return 0;
                    }
                    let prev_start = self.line_start(ls - 1);
                    p = prev_start + col.min(ls - 1 - prev_start);
                }
                p
            }
            Motion::Down | Motion::PageDown(_) => {
                let lines = if let Motion::PageDown(k) = motion {
                    k
                } else {
                    1
                };
                let mut p = head;
                for _ in 0..lines {
                    let le = self.line_end(p);
                    if le >= n {
                        return n;
                    }
                    let next_start = le + 1;
                    p = next_start + col.min(self.line_end(next_start) - next_start);
                }
                p
            }
            Motion::Home => {
                let ls = self.line_start(head);
                let first = ls
                    + self.chars[ls..]
                        .iter()
                        .take_while(|c| **c == ' ' || **c == '\t')
                        .count();
                if head == first {
                    ls
                } else {
                    first.min(self.line_end(head))
                }
            }
            Motion::End => self.line_end(head),
            Motion::WordLeft => {
                let mut p = head;
                while p > 0 && !is_word(self.chars[p - 1]) && self.chars[p - 1] != '\n' {
                    p -= 1;
                }
                while p > 0 && is_word(self.chars[p - 1]) {
                    p -= 1;
                }
                if p == head && p > 0 {
                    p - 1
                } else {
                    p
                }
            }
            Motion::WordRight => {
                let mut p = head;
                while p < n && is_word(self.chars[p]) {
                    p += 1;
                }
                while p < n && !is_word(self.chars[p]) && self.chars[p] != '\n' {
                    p += 1;
                }
                if p == head && p < n {
                    p + 1
                } else {
                    p
                }
            }
            Motion::DocStart => 0,
            Motion::DocEnd => n,
        }
    }

    pub fn select_all(&mut self) {
        self.cursors = vec![Cursor {
            anchor: 0,
            head: self.chars.len(),
        }];
    }

    pub fn add_cursor(&mut self, pos: usize) {
        self.cursors.push(Cursor::at(pos.min(self.chars.len())));
        self.normalize();
    }

    pub fn word_range(&self, pos: usize) -> (usize, usize) {
        let (mut a, mut b) = (pos.min(self.chars.len()), pos.min(self.chars.len()));
        while a > 0 && is_word(self.chars[a - 1]) {
            a -= 1;
        }
        while b < self.chars.len() && is_word(self.chars[b]) {
            b += 1;
        }
        (a, b)
    }

    /// Ctrl+D: selects the word under the last cursor, then each next occurrence of the selection.
    pub fn select_next_occurrence(&mut self) {
        let last = *self.cursors.last().expect("at least one cursor");
        if last.is_empty() {
            let (a, b) = self.word_range(last.head);
            if a != b {
                *self.cursors.last_mut().expect("cursor") = Cursor { anchor: a, head: b };
            }
            return;
        }
        let (a, b) = last.range();
        let needle: Vec<char> = self.chars[a..b].to_vec();
        let n = self.chars.len();
        for step in 1..=n {
            let from = (b + step - 1) % n;
            if from + needle.len() <= n && self.chars[from..from + needle.len()] == needle[..] {
                if self
                    .cursors
                    .iter()
                    .all(|c| c.range() != (from, from + needle.len()))
                {
                    self.cursors.push(Cursor {
                        anchor: from,
                        head: from + needle.len(),
                    });
                    self.normalize();
                }
                return;
            }
        }
    }
}

//! Text buffer with multiple cursors and the editing rules of a code editor (pairs, indentation, comments).

use crate::config;

mod cursors;
mod editing;
mod lines;
#[cfg(test)]
mod tests;

pub const INDENT: &str = "    ";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Cursor {
    pub anchor: usize,
    pub head: usize,
}

impl Cursor {
    pub fn at(pos: usize) -> Self {
        Self {
            anchor: pos,
            head: pos,
        }
    }
    pub fn range(&self) -> (usize, usize) {
        (self.anchor.min(self.head), self.anchor.max(self.head))
    }
    pub fn is_empty(&self) -> bool {
        self.anchor == self.head
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motion {
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    WordLeft,
    WordRight,
    DocStart,
    DocEnd,
    PageUp(usize),
    PageDown(usize),
}

struct Edit {
    start: usize,
    end: usize,
    text: Vec<char>,
    caret: usize,
}

#[derive(Clone)]
pub struct Buffer {
    pub chars: Vec<char>,
    pub cursors: Vec<Cursor>,
}

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn closer(open: char) -> Option<char> {
    Some(match open {
        '(' => ')',
        '[' => ']',
        '{' => '}',
        '"' => '"',
        '\'' => '\'',
        _ => return None,
    })
}

impl Buffer {
    pub fn new(text: &str) -> Self {
        Self {
            chars: text.chars().collect(),
            cursors: vec![Cursor::at(0)],
        }
    }

    pub fn text(&self) -> String {
        self.chars.iter().collect()
    }

    pub fn set_text(&mut self, text: &str) {
        self.chars = text.chars().collect();
        let n = self.chars.len();
        for c in &mut self.cursors {
            c.anchor = c.anchor.min(n);
            c.head = c.head.min(n);
        }
    }
}

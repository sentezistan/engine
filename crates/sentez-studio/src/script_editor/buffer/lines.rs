use super::*;

impl Buffer {
    pub fn line_count(&self) -> usize {
        self.chars.iter().filter(|c| **c == '\n').count() + 1
    }

    pub fn line_of(&self, pos: usize) -> usize {
        self.chars[..pos.min(self.chars.len())]
            .iter()
            .filter(|c| **c == '\n')
            .count()
    }

    pub fn line_start(&self, pos: usize) -> usize {
        let mut p = pos.min(self.chars.len());
        while p > 0 && self.chars[p - 1] != '\n' {
            p -= 1;
        }
        p
    }

    pub fn line_end(&self, pos: usize) -> usize {
        let mut p = pos.min(self.chars.len());
        while p < self.chars.len() && self.chars[p] != '\n' {
            p += 1;
        }
        p
    }

    pub fn line_start_of(&self, line: usize) -> usize {
        let mut seen = 0;
        for (i, c) in self.chars.iter().enumerate() {
            if seen == line {
                return self.line_start(i);
            }
            if *c == '\n' {
                seen += 1;
            }
        }
        self.chars.len()
    }

    pub(super) fn indent_of_line(&self, pos: usize) -> Vec<char> {
        let s = self.line_start(pos);
        self.chars[s..]
            .iter()
            .take_while(|c| **c == ' ' || **c == '\t')
            .copied()
            .collect()
    }

    pub(super) fn lines_touched(&self) -> Vec<usize> {
        let mut starts: Vec<usize> = Vec::new();
        for c in &self.cursors {
            let (a, b) = c.range();
            let last = if b > a && b > 0 && self.chars[b - 1] == '\n' {
                b - 1
            } else {
                b
            };
            let mut p = self.line_start(a);
            loop {
                if !starts.contains(&p) {
                    starts.push(p);
                }
                let end = self.line_end(p);
                if end >= last || end >= self.chars.len() {
                    break;
                }
                p = end + 1;
            }
        }
        starts.sort();
        starts
    }
}

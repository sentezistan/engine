//! Snippet templates with tab stops: `$1`, `$2`, … are visited in order and `$0` comes last.

/// Tab stops still to visit, kept as distances from the end of the text so typing at the
/// current stop does not move them.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Stops {
    start: usize,
    from_end: Vec<usize>,
}

/// Removes the markers from `template`; returns the text and the stops' character offsets in
/// visiting order.
pub(super) fn expand(template: &str) -> (String, Vec<usize>) {
    let mut text = String::new();
    let mut length = 0;
    let mut stops: Vec<(u32, usize)> = Vec::new();
    let mut chars = template.chars().peekable();
    while let Some(ch) = chars.next() {
        let number = chars
            .peek()
            .filter(|next| next.is_ascii_digit())
            .map(|&next| u32::from(next) - u32::from('0'));
        match number {
            Some(n) if ch == '$' => {
                chars.next();
                stops.push((if n == 0 { u32::MAX } else { n }, length));
            }
            _ => {
                text.push(ch);
                length += 1;
            }
        }
    }
    stops.sort_by_key(|&(n, _)| n);
    (text, stops.into_iter().map(|(_, at)| at).collect())
}

impl Stops {
    /// The stops after the first, for a snippet inserted at `start` into a text of `len`.
    pub(super) fn new(start: usize, len: usize, rest: &[usize]) -> Option<Self> {
        (!rest.is_empty()).then(|| Self {
            start,
            from_end: rest
                .iter()
                .rev()
                .map(|at| len.saturating_sub(start + at))
                .collect(),
        })
    }

    /// Where Tab goes from `caret`; `None` ends the snippet because the caret left it.
    pub(super) fn advance(&mut self, caret: usize, len: usize) -> Option<usize> {
        let next = len.checked_sub(self.from_end.pop()?)?;
        (caret >= self.start && caret <= next).then_some(next)
    }

    pub(super) fn is_done(&self) -> bool {
        self.from_end.is_empty()
    }
}

impl super::EditorState {
    /// Tab moves to the next stop and Escape ends the snippet; `true` when the key was used.
    pub(super) fn snippet_key(&mut self, event: &egui::Event) -> bool {
        let egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            return false;
        };
        let Some(stops) = &mut self.stops else {
            return false;
        };
        match key {
            egui::Key::Tab if !modifiers.shift => {
                let caret = self.buf.cursors[0].head;
                let target = stops.advance(caret, self.buf.chars.len());
                if target.is_none() || stops.is_done() {
                    self.stops = None;
                }
                let Some(at) = target else {
                    return false;
                };
                self.buf.cursors = vec![super::Cursor::at(at)];
                true
            }
            egui::Key::Escape => {
                self.stops = None;
                false
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stops_are_visited_by_number_and_follow_typing() {
        let (text, stops) = expand("for $1 in $2 do\n$0\nend");
        assert_eq!(text, "for  in  do\n\nend");
        assert_eq!(stops, vec![4, 8, 12]);
        let mut rest = Stops::new(0, text.len(), &stops[1..]).unwrap();
        // Five characters typed at the first stop push the others along.
        let len = text.len() + 5;
        assert_eq!(rest.advance(stops[0] + 5, len), Some(13));
        assert_eq!(rest.advance(13, len), Some(17));
        assert!(rest.is_done());
    }

    #[test]
    fn leaving_the_snippet_cancels_it() {
        let mut rest = Stops::new(10, 30, &[5]).unwrap();
        assert_eq!(rest.advance(2, 30), None);
        let mut rest = Stops::new(10, 30, &[5]).unwrap();
        assert_eq!(rest.advance(20, 30), None);
    }
}

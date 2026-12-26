//! Find / replace state and match search.

#[derive(Clone, Default)]
pub struct FindState {
    pub open: bool,
    pub replace: bool,
    pub query: String,
    pub with: String,
    pub case_sensitive: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub project: bool,
    pub focus: bool,
    pub current: usize,
}

impl FindState {
    pub fn pattern(&self) -> Result<regex::Regex, regex::Error> {
        let source = if self.regex {
            self.query.clone()
        } else {
            regex::escape(&self.query)
        };
        let source = if self.whole_word {
            format!(r"\b(?:{source})\b")
        } else {
            source
        };
        regex::RegexBuilder::new(&source)
            .multi_line(true)
            .case_insensitive(!self.case_sensitive)
            .build()
    }

    pub fn expanded(&self, chars: &[char], selected: (usize, usize)) -> Option<String> {
        if !self.regex {
            return Some(self.with.clone());
        }
        let text: String = chars.iter().collect();
        let at = chars[..selected.0].iter().map(|c| c.len_utf8()).sum();
        let caps = self.pattern().ok()?.captures_at(&text, at)?;
        let mut out = String::new();
        caps.expand(&braced(&self.with), &mut out);
        Some(out)
    }

    pub fn replaced(&self, chars: &[char]) -> Option<String> {
        if self.matches(chars).is_empty() {
            return None;
        }
        if !self.regex {
            return Some(replace_all(chars, &self.matches(chars), &self.with));
        }
        let text: String = chars.iter().collect();
        Some(
            self.pattern()
                .ok()?
                .replace_all(&text, braced(&self.with).as_str())
                .into_owned(),
        )
    }

    pub fn matches(&self, chars: &[char]) -> Vec<(usize, usize)> {
        if self.regex && !self.query.is_empty() {
            let Ok(re) = self.pattern() else {
                return Vec::new();
            };
            let text: String = chars.iter().collect();
            let mut offset = 0;
            let mut index = 0;
            return re
                .find_iter(&text)
                .map(|m| {
                    let start = index + text[offset..m.start()].chars().count();
                    offset = m.end();
                    index = start + m.as_str().chars().count();
                    (start, index)
                })
                .collect();
        }
        let mut found = matches(chars, &self.query, self.case_sensitive);
        if self.whole_word {
            let word = |c: &char| c.is_alphanumeric() || *c == '_';
            found.retain(|(a, b)| {
                !(*a > 0 && word(&chars[a - 1])) && !chars.get(*b).is_some_and(word)
            });
        }
        found
    }
}

/// Writes `$1x` as `${1}x`, so a group number is not read together with the text after it.
fn braced(with: &str) -> String {
    let mut out = String::new();
    let mut chars = with.chars().peekable();
    while let Some(c) = chars.next() {
        out.push(c);
        if c != '$' {
            continue;
        }
        if chars.next_if_eq(&'$').is_some() {
            out.push('$');
        } else if chars.peek().is_some_and(char::is_ascii_digit) {
            out.push('{');
            while let Some(d) = chars.next_if(char::is_ascii_digit) {
                out.push(d);
            }
            out.push('}');
        }
    }
    out
}

pub fn matches(chars: &[char], query: &str, case_sensitive: bool) -> Vec<(usize, usize)> {
    if query.is_empty() {
        return Vec::new();
    }
    let fold = |c: char| {
        if case_sensitive {
            c
        } else {
            c.to_lowercase().next().unwrap_or(c)
        }
    };
    let hay: Vec<char> = chars.iter().map(|c| fold(*c)).collect();
    let needle: Vec<char> = query.chars().map(fold).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i + needle.len() <= hay.len() {
        if hay[i..i + needle.len()] == needle[..] {
            out.push((i, i + needle.len()));
            i += needle.len();
        } else {
            i += 1;
        }
    }
    out
}

/// Index of the first match at or after `from`, wrapping around.
pub fn next_from(found: &[(usize, usize)], from: usize, forward: bool) -> Option<usize> {
    if found.is_empty() {
        return None;
    }
    if forward {
        Some(found.iter().position(|m| m.0 >= from).unwrap_or(0))
    } else {
        Some(
            found
                .iter()
                .rposition(|m| m.1 <= from)
                .unwrap_or(found.len() - 1),
        )
    }
}

pub fn replace_all(chars: &[char], found: &[(usize, usize)], with: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    for (a, b) in found {
        out.extend(&chars[at..*a]);
        out.push_str(with);
        at = *b;
    }
    out.extend(&chars[at..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_case_insensitively_and_replaces_all() {
        let chars: Vec<char> = "Foo foo FOO".chars().collect();
        let m = matches(&chars, "foo", false);
        assert_eq!(m, [(0, 3), (4, 7), (8, 11)]);
        assert_eq!(matches(&chars, "foo", true), [(4, 7)]);
        assert_eq!(replace_all(&chars, &m, "x"), "x x x");
    }

    #[test]
    fn next_and_previous_wrap_around() {
        let m = [(0, 1), (5, 6)];
        assert_eq!(next_from(&m, 2, true), Some(1));
        assert_eq!(next_from(&m, 7, true), Some(0));
        assert_eq!(next_from(&m, 5, false), Some(0));
        assert_eq!(next_from(&m, 0, false), Some(1));
    }
}

#[test]
fn unicode_capture_replacement() {
    let mut state = FindState {
        regex: true,
        query: r"id(\d+)".into(),
        with: "key_$1".into(),
        ..Default::default()
    };
    let chars: Vec<_> = "ş id42 ID7".chars().collect();
    assert_eq!(state.matches(&chars), [(2, 6), (7, 10)]);
    assert_eq!(state.expanded(&chars, (2, 6)).unwrap(), "key_42");
    assert_eq!(state.replaced(&chars).unwrap(), "ş key_42 key_7");
    state.query = "(".into();
    assert!(state.replaced(&chars).is_none());
}

#[test]
fn group_number_followed_by_text_and_turkish_words() {
    let mut state = FindState {
        regex: true,
        query: r"(\w+)=(\w+)".into(),
        with: "$2_x=$1 $$1".into(),
        ..Default::default()
    };
    let chars: Vec<_> = "ağ=çöp".chars().collect();
    assert_eq!(state.replaced(&chars).unwrap(), "çöp_x=ağ $1");
    state.regex = false;
    state.query = "ÇÖP".into();
    state.whole_word = true;
    let chars: Vec<_> = "çöp çöpçü Çöp".chars().collect();
    assert_eq!(state.matches(&chars), [(0, 3), (10, 13)]);
    state.case_sensitive = true;
    assert!(state.matches(&chars).is_empty());
}

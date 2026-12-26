//! Which blocks and brackets are still open, for indentation and automatic `end`.

use super::lexer::{tokenize, Kind, Token};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Open {
    Function,
    If,
    Do,
    Repeat,
    Paren,
    Brace,
    Bracket,
}

impl Open {
    pub fn is_block(self) -> bool {
        !matches!(self, Open::Paren | Open::Brace | Open::Bracket)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Opener {
    pub kind: Open,
    pub pos: usize,
}

/// Openers without a closer, outermost first.
pub fn unclosed(chars: &[char]) -> Vec<Opener> {
    let tokens = tokenize(chars);
    let mut stack: Vec<Opener> = Vec::new();
    let mut prev = String::new();
    let mut if_expressions = 0usize;
    for t in &tokens {
        if matches!(t.kind, Kind::Comment) {
            continue;
        }
        if matches!(t.kind, Kind::Str | Kind::Number) {
            prev = "0".into();
            continue;
        }
        let word = t.text(chars);
        let open = match word.as_str() {
            "function" => Some(Open::Function),
            "do" => Some(Open::Do),
            "repeat" => Some(Open::Repeat),
            "if" => {
                if expects_value(&prev) || (if_expressions > 0 && matches!(&*prev, "then" | "else"))
                {
                    if_expressions += 1;
                    None
                } else {
                    Some(Open::If)
                }
            }
            "else" => {
                if_expressions = if_expressions.saturating_sub(1);
                None
            }
            "(" => Some(Open::Paren),
            "{" => Some(Open::Brace),
            "[" => Some(Open::Bracket),
            "end" => {
                while stack.pop().is_some_and(|o| !o.kind.is_block()) {}
                None
            }
            "until" => {
                while stack.pop().is_some_and(|o| o.kind != Open::Repeat) {}
                None
            }
            ")" => close(&mut stack, Open::Paren),
            "}" => close(&mut stack, Open::Brace),
            "]" => close(&mut stack, Open::Bracket),
            _ => None,
        };
        if let Some(kind) = open {
            stack.push(Opener { kind, pos: t.start });
        }
        prev = word;
    }
    stack
}

fn close(stack: &mut Vec<Opener>, kind: Open) -> Option<Open> {
    if let Some(i) = stack.iter().rposition(|o| o.kind == kind) {
        stack.remove(i);
    }
    None
}

fn expects_value(prev: &str) -> bool {
    matches!(
        prev,
        "=" | "("
            | "{"
            | "["
            | ","
            | "return"
            | "and"
            | "or"
            | "not"
            | "+"
            | "-"
            | "*"
            | "/"
            | "//"
            | "%"
            | "^"
            | ".."
            | "=="
            | "~="
            | "<"
            | ">"
            | "<="
            | ">="
            | "+="
            | "-="
            | "*="
            | "/="
            | "..="
    )
}

/// Whether `pos` is inside a comment or a string literal; the flag marks a backtick string.
pub fn in_text(chars: &[char], pos: usize) -> Option<bool> {
    let tokens: Vec<Token> = tokenize(chars);
    let t = tokens
        .iter()
        .find(|t| t.start < pos && pos <= t.end && matches!(t.kind, Kind::Comment | Kind::Str))?;
    let first = chars[t.start];
    let closed = match t.kind {
        Kind::Str if matches!(first, '"' | '\'' | '`') => {
            t.end - t.start > 1 && chars[t.end - 1] == first
        }
        Kind::Str => chars[t.end - 1] == ']',
        _ => chars.get(t.start + 2) == Some(&'[') && chars[t.end - 1] == ']',
    };
    (pos < t.end || !closed).then_some(first == '`')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(src: &str) -> Vec<Open> {
        let c: Vec<char> = src.chars().collect();
        unclosed(&c).into_iter().map(|o| o.kind).collect()
    }

    #[test]
    fn statements_open_blocks_and_expressions_do_not() {
        assert_eq!(kinds("function f() if a then"), [Open::Function, Open::If]);
        assert_eq!(kinds("local x = if a then 1 else 2"), []);
        assert_eq!(kinds("for i = 1, 2 do end repeat"), [Open::Repeat]);
        assert_eq!(
            kinds("x:Connect(function() -- end"),
            [Open::Paren, Open::Function]
        );
        assert_eq!(kinds("print('do (') until"), []);
    }

    #[test]
    fn text_positions() {
        let c: Vec<char> = "a 'b' -- c".chars().collect();
        assert_eq!(in_text(&c, 2), None);
        assert_eq!(in_text(&c, 4), Some(false));
        assert_eq!(in_text(&c, 5), None);
        assert_eq!(in_text(&c, 10), Some(false));
    }
}

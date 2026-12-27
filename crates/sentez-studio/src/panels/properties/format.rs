//! Value text shown in the Properties panel and parsed back from it.

use super::components;
use sentez_types::Variant;

pub fn parse_number(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

pub fn number(x: f64) -> String {
    let s = format!("{:.3}", x);
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() {
        "0".into()
    } else {
        s.into()
    }
}

/// One-line text of a compound value (`1, 2, 3`), or None for simple values.
pub fn summary(v: &Variant) -> Option<String> {
    let n = components::get(v)?;
    let parts: Vec<String> = n.iter().map(|x| number(*x)).collect();
    Some(match v {
        Variant::UDim2(_) => format!(
            "{{{}, {}}}, {{{}, {}}}",
            parts[0], parts[1], parts[2], parts[3]
        ),
        Variant::UDim(_) => format!("{}, {}", parts[0], parts[1]),
        _ => parts.join(", "),
    })
}

/// Parses `text` into a value of the same type as `template`.
pub fn parse_compound(template: &Variant, text: &str) -> Option<Variant> {
    let cleaned: String = text
        .chars()
        .map(|c| {
            if matches!(c, '{' | '}' | '[' | ']' | '(' | ')') {
                ' '
            } else {
                c
            }
        })
        .collect();
    let nums = cleaned
        .split(',')
        .map(parse_number)
        .collect::<Option<Vec<_>>>()?;
    if nums.len() != components::labels(template)?.len() {
        return None;
    }
    components::from_all(template, &nums)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::{UDim2, Vector3};

    #[test]
    fn invalid_input_cannot_shift_axes_or_overflow() {
        let v = Variant::Vector3(sentez_types::Vector3::new(1.0, 2.0, 3.0));
        for input in ["1,,2,3", "NaN,2,3", "1,inf,3", "1,2,1e99"] {
            assert!(parse_compound(&v, input).is_none());
        }
    }

    #[test]
    fn numbers_drop_trailing_zeros() {
        assert_eq!(number(1.0), "1");
        assert_eq!(number(1.5), "1.5");
        assert_eq!(number(-0.0001), "0");
        assert_eq!(number(2.12345), "2.123");
    }

    #[test]
    fn vector_text_round_trips() {
        let v = Variant::Vector3(Vector3::new(1.0, 2.5, -3.0));
        let text = summary(&v).unwrap();
        assert_eq!(text, "1, 2.5, -3");
        assert_eq!(parse_compound(&v, &text), Some(v));
    }

    #[test]
    fn udim2_text_uses_braces() {
        let v = Variant::UDim2(UDim2::new(0.5, 10, 1.0, 0));
        let text = summary(&v).unwrap();
        assert_eq!(text, "{0.5, 10}, {1, 0}");
        assert_eq!(parse_compound(&v, &text), Some(v));
    }

    #[test]
    fn wrong_component_count_is_rejected() {
        let v = Variant::Vector3(Vector3::new(0.0, 0.0, 0.0));
        assert!(parse_compound(&v, "1, 2").is_none());
        assert!(parse_compound(&v, "a, b, c").is_none());
    }
}

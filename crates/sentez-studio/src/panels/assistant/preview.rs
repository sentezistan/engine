//! Agent replies arrive as a JSON proposal. Show only its prose while it streams.
const FIELD: &str = "\"message\"";

pub(super) fn visible(raw: &str) -> String {
    let text = raw.trim_start();
    if !(text.starts_with('{') || text.starts_with('`')) {
        return raw.to_owned();
    }
    message(text).unwrap_or_default()
}

fn message(text: &str) -> Option<String> {
    let after = &text[text.find(FIELD)? + FIELD.len()..];
    let value = after
        .trim_start()
        .strip_prefix(':')?
        .trim_start()
        .strip_prefix('"')?;
    let mut escaped = false;
    let end = value
        .char_indices()
        .find(|&(_, c)| {
            let closing = c == '"' && !escaped;
            escaped = c == '\\' && !escaped;
            closing
        })
        .map_or(value.len(), |(index, _)| index);
    let mut part = &value[..end];
    for _ in 0..=crate::config::assistant().escape_limit {
        if let Ok(decoded) = serde_json::from_str(&format!("\"{part}\"")) {
            return Some(decoded);
        }
        let (last, _) = part.char_indices().next_back()?;
        part = &part[..last];
    }
    None
}

#[test]
fn streaming_proposals_never_show_json() {
    assert_eq!(visible("{\"mess"), "");
    assert_eq!(visible("{\"message\":\"Bir ka"), "Bir ka");
    assert_eq!(visible("{\"message\":\"a\\"), "a");
    assert_eq!(visible("{\"message\":\"a\\u01"), "a");
    assert_eq!(
        visible("```json\n{\"message\": \"say \\\"hi\\\"\",\"operations\":["),
        "say \"hi\""
    );
    assert_eq!(visible("Plain answer"), "Plain answer");
}

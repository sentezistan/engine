//! Player- and user-visible strings (`data/config/engine/strings.toml`), parsed once.

use std::collections::HashMap;
use std::fmt::{Display, Write};
use std::sync::OnceLock;

fn table() -> &'static HashMap<String, String> {
    static TABLE: OnceLock<HashMap<String, String>> = OnceLock::new();
    TABLE.get_or_init(|| {
        toml::from_str(include_str!("../../../data/config/engine/strings.toml"))
            .expect("data/config/engine/strings.toml is valid")
    })
}

/// The string stored under `key`; an unknown key is shown as itself.
pub fn get(key: &'static str) -> &'static str {
    table().get(key).map_or(key, String::as_str)
}

/// The string under `key` with its `{…}` placeholders replaced by `args` in order.
pub fn fill(key: &'static str, args: &[&dyn Display]) -> String {
    let mut rest = get(key);
    let mut args = args.iter();
    let mut out = String::new();
    while let Some(open) = rest.find('{') {
        let Some(len) = rest[open..].find('}') else {
            break;
        };
        out.push_str(&rest[..open]);
        match args.next() {
            Some(arg) => {
                let _ = write!(out, "{arg}");
            }
            None => out.push_str(&rest[open..=open + len]),
        }
        rest = &rest[open + len + 1..];
    }
    out.push_str(rest);
    out
}

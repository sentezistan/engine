//! Generates `names::*` from the class definitions of `sentez-reflection`, which this crate cannot depend on.
use std::{collections::BTreeSet, fmt::Write, path::PathBuf};

fn main() {
    let dir = "../sentez-reflection/src/classes";
    println!("cargo:rerun-if-changed={dir}");
    let mut names = BTreeSet::new();
    let mut pending = vec![PathBuf::from(dir)];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            pending.extend(std::fs::read_dir(path).unwrap().map(|e| e.unwrap().path()));
            continue;
        }
        let source = std::fs::read_to_string(path).unwrap();
        for line in source.lines().map(str::trim) {
            let words = |rest: &str| -> Vec<String> {
                rest.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect()
            };
            if let Some(rest) = line.strip_prefix("datatype!(") {
                names.extend(words(rest));
            } else if let Some(rest) = line.strip_prefix("class!(") {
                names.extend(words(rest).into_iter().take(1));
            } else if let Some(rest) = line
                .strip_prefix("prop ")
                .or_else(|| line.strip_prefix("event "))
            {
                // Quoted names are not identifiers and get no constant.
                if !rest.starts_with('"') {
                    names.extend(words(rest).into_iter().take(1));
                }
            }
        }
    }
    let mut code = String::new();
    for n in names {
        if n.starts_with(|c: char| c.is_ascii_uppercase()) && n != "Self" {
            writeln!(&mut code, "pub const {n}: &str = {n:?};").unwrap();
        }
    }
    std::fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("names.rs"),
        code,
    )
    .unwrap();
}

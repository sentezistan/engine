use std::{collections::BTreeSet, fmt::Write, path::PathBuf};
fn main() {
    let path = "../../data/schema/classes.json";
    println!("cargo:rerun-if-changed={path}");
    let api: serde_json::Value = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut names = BTreeSet::new();
    for class in api["classes"].as_array().unwrap() {
        names.insert(class["name"].as_str().unwrap());
        for m in class["members"].as_array().unwrap() {
            if m["kind"] == "Property" {
                names.insert(m["name"].as_str().unwrap());
            }
        }
    }
    let mut code = String::new();
    for n in names {
        if n.starts_with(|c: char| c.is_ascii_uppercase())
            && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && n != "Self"
        {
            writeln!(&mut code, "pub const {n}: &str = {n:?};").unwrap();
        }
    }
    std::fs::write(
        PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("names.rs"),
        code,
    )
    .unwrap();
}

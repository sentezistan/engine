use std::{collections::BTreeSet, fmt::Write, path::PathBuf};
fn main() {
    let path = "../../data/schema/classes.json";
    let datatypes = "../sentez-reflection/src/classes/datatypes.rs";
    println!("cargo:rerun-if-changed={path}");
    println!("cargo:rerun-if-changed={datatypes}");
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
    let source = std::fs::read_to_string(datatypes).unwrap();
    for line in source.lines() {
        if let Some(rest) = line.trim().strip_prefix("datatype!(") {
            names.extend(
                rest.split(|c: char| !c.is_ascii_alphanumeric())
                    .filter(|s| !s.is_empty()),
            );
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

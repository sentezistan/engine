include!("../sentez-project/src/winres.rs");

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    link_app_icon(&std::path::Path::new(&dir).join("../.."));
}

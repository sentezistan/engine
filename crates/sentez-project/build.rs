use std::{env, fs, path::PathBuf};

fn main() {
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let table = root.join("data/brand/brand.toml");
    println!("cargo:rerun-if-changed={}", table.display());
    let brand: toml::Table = fs::read_to_string(&table).unwrap().parse().unwrap();
    let mut out = String::new();
    for (name, key) in [
        ("APP_ICO", "app_icon"),
        ("LOGO_ON_DARK", "logo_on_dark"),
        ("LOGO_ON_LIGHT", "logo_on_light"),
    ] {
        let path = root.join(brand["files"][key].as_str().unwrap());
        println!("cargo:rerun-if-changed={}", path.display());
        let path = fs::canonicalize(&path).unwrap();
        out += &format!(
            "pub const {name}: &[u8] = include_bytes!({:?});\n",
            path.display().to_string()
        );
    }
    let height = brand["ui"]["top_bar_height"].as_float().unwrap();
    out += &format!("pub const TOP_BAR_LOGO_HEIGHT: f32 = {height:?};\n");
    let dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(dir.join("brand.rs"), out).unwrap();
}

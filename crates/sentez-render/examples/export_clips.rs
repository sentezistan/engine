//! Writes `data/animations/<Name>.toml` for every animation of the default character asset.
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/animations");
    std::fs::create_dir_all(&dir)?;
    let mut total = 0;
    for clip in sentez_render::clip_export::export_all()? {
        let text = clip.to_toml();
        total += text.len();
        std::fs::write(dir.join(format!("{}.toml", clip.name)), text)?;
    }
    println!("{total} bytes");
    Ok(())
}

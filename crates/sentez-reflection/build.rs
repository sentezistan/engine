use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

fn collect(dir: &Path, files: &mut Vec<PathBuf>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            collect(&path, files)?;
        } else if path.extension().is_some_and(|ext| ext == "rs")
            && path.parent() != Some(Path::new("src/classes"))
        {
            files.push(path);
        }
    }
    Ok(())
}

fn main() -> io::Result<()> {
    let root = Path::new("src/classes");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut files = Vec::new();
    collect(root, &mut files)?;
    files.sort();
    let mut registry = String::from("&[\n");
    for path in files {
        let file = fs::canonicalize(path)?;
        registry.push_str(&format!("include!({:?}),\n", file));
    }
    registry.push(']');
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo provides OUT_DIR"));
    fs::write(out.join("class_registry.rs"), registry)
}

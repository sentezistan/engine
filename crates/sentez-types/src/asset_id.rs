//! Local project asset IDs shared by the editor, renderer and exporter.

use std::path::{Path, PathBuf};

pub mod index;

pub fn project_prefix() -> &'static str {
    crate::text::get("render_sky_images.project")
}

/// Importers resolve references relative to the model's own directory.
pub fn sibling_id(uri: &str) -> String {
    format!("{}{}", project_prefix(), uri.trim_start_matches("./"))
}

/// One portable path component, also used for new imports.
pub fn valid_name(name: &str) -> bool {
    !matches!(name, "" | "." | "..") && !name.contains(['/', '\\', ':'])
}

/// Resolve an existing project file without following symbolic links.
pub fn project_file(root: &Path, id: &str) -> Option<PathBuf> {
    if id.starts_with(index::prefix()) {
        let table = index::load(root).ok()?;
        return resolve(root, table.get(id)?);
    }
    resolve(root, id)
}

fn resolve(root: &Path, id: &str) -> Option<PathBuf> {
    let relative = id.strip_prefix(project_prefix())?;
    let path = existing(root, relative)?;
    path.is_file().then_some(path)
}

/// Existing destination within the project. An empty relative path selects the root.
pub fn project_directory(root: &Path, relative: &str) -> Option<PathBuf> {
    let path = existing(root, relative)?;
    path.is_dir().then_some(path)
}

fn existing(root: &Path, relative: &str) -> Option<PathBuf> {
    if root.is_symlink() {
        return None;
    }
    if relative.is_empty() {
        return root.canonicalize().ok();
    }
    let mut path = root.to_owned();
    for part in relative.split('/') {
        if !valid_name(part) {
            return None;
        }
        path.push(part);
        if path.is_symlink() {
            return None;
        }
    }
    let path = path.canonicalize().ok()?;
    path.starts_with(root.canonicalize().ok()?).then_some(path)
}

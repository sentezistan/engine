//! Local project asset IDs shared by the editor, renderer and exporter.

use std::path::{Path, PathBuf};

pub mod index;

pub fn project_prefix() -> &'static str {
    crate::text::get("render_sky_images.project")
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
    if root.is_symlink() {
        return None;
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
    (path.starts_with(root.canonicalize().ok()?) && path.is_file()).then_some(path)
}

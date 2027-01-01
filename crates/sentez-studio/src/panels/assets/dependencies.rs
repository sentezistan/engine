//! Reverse references for all project models, including models never placed in the scene.
use super::files;
use sentez_import::{FormatRegistry, ImportContext};
use sentez_types::asset_id::{project_file, project_prefix};
use std::cell::Cell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

#[derive(Default)]
pub(super) struct Index {
    users: HashMap<String, Vec<String>>,
    pub skipped: usize,
}

impl Index {
    pub fn users(&self, id: &str) -> &[String] {
        self.users.get(id).map_or(&[], Vec::as_slice)
    }

    pub fn build(dir: &Path, ids: &[String], cancelled: impl Fn() -> bool) -> Self {
        let mut index = Self::default();
        let formats = FormatRegistry::embedded();
        for id in ids {
            if cancelled() {
                break;
            }
            if !id.starts_with(project_prefix()) || !files::is_model(id) {
                continue;
            }
            if index.add(dir, id, &formats).is_err() {
                index.skipped += 1;
            }
        }
        index
    }

    fn add(&mut self, root: &Path, id: &str, formats: &FormatRegistry) -> io::Result<()> {
        let path = project_file(root, id).ok_or(io::ErrorKind::NotFound)?;
        let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let source = File::open(&path)?;
        let size = source.metadata()?.len();
        let limit = formats.limits.max_file_bytes as u64;
        if size > limit {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let remaining = Cell::new(limit - size);
        let incomplete = Cell::new(false);
        let resolve = |name: &str| {
            let read = || {
                let file = File::open(sibling(dir, name)?).ok()?;
                let mut data = Vec::new();
                let available = remaining.get();
                file.take(available + 1).read_to_end(&mut data).ok()?;
                remaining.set(available.checked_sub(data.len() as u64)?);
                Some(data)
            };
            let data = read();
            if data.is_none() {
                incomplete.set(true);
            }
            data
        };
        let context = ImportContext {
            resolver: Some(&resolve),
        };
        let root = root.canonicalize()?;
        for name in formats.dependencies(id, source, &context)? {
            let Some(file) = sibling(dir, &name) else {
                continue;
            };
            let Ok(relative) = file.strip_prefix(&root) else {
                continue;
            };
            let relative = relative.to_string_lossy().replace('\\', "/");
            let key = format!("{}{relative}", project_prefix());
            if key != id {
                let models = self.users.entry(key).or_default();
                if models.last().is_none_or(|last| last != id) {
                    models.push(id.into());
                }
            }
        }
        if incomplete.get() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        Ok(())
    }
}

fn sibling(dir: &Path, name: &str) -> Option<std::path::PathBuf> {
    project_file(dir, &sentez_types::asset_id::sibling_id(name))
}

#[cfg(test)]
mod tests;

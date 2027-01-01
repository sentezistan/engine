//! Create stable references only on explicit assignment. Browsing never modifies a project.
use super::{root, EditorSession};
use sentez_types::asset_id::{index, project_file, project_prefix};
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;

fn find<'a>(table: &'a index::Table, path: &str) -> Option<&'a str> {
    table
        .iter()
        .find_map(|(key, value)| (value == path).then_some(key.as_str()))
}

pub(super) fn existing(root: &Path, path: &str) -> io::Result<Option<String>> {
    Ok(find(index::load(root)?.as_ref(), path).map(str::to_owned))
}

pub(super) struct Edit {
    root: PathBuf,
    _lock: fs::File,
    table: Arc<index::Table>,
}

impl Edit {
    pub(super) fn begin(root: &Path) -> io::Result<Self> {
        let path = root.join(index::lock_name());
        if root.is_symlink() || path.is_symlink() {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let lock = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        lock.try_lock().map_err(io::Error::other)?;
        index::invalidate();
        Ok(Self {
            root: root.into(),
            _lock: lock,
            table: index::load(root)?,
        })
    }

    pub(super) fn key(&self, path: &str) -> Option<String> {
        find(&self.table, path).map(str::to_owned)
    }

    fn save(&self) -> io::Result<()> {
        let data = toml::to_string(self.table.as_ref()).map_err(io::Error::other)?;
        if data.len() > index::limit() {
            return Err(io::ErrorKind::FileTooLarge.into());
        }
        let mut tmp = tempfile::NamedTempFile::new_in(&self.root)?;
        tmp.write_all(data.as_bytes())?;
        tmp.as_file().sync_all()?;
        tmp.persist(self.root.join(index::filename()))?;
        index::invalidate();
        Ok(())
    }

    pub(super) fn rename(&mut self, old: &str, new: &str) -> io::Result<()> {
        if self.key(new).is_some() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        if let Some(key) = self.key(old) {
            Arc::make_mut(&mut self.table).insert(key, new.into());
            self.save()?;
        }
        Ok(())
    }

    pub(super) fn delete(&mut self, path: &str, file: &Path) -> io::Result<()> {
        let Some(key) = self.key(path) else {
            return fs::remove_file(file);
        };
        Arc::make_mut(&mut self.table).remove(&key);
        self.save()?;
        if let Err(error) = fs::remove_file(file) {
            Arc::make_mut(&mut self.table).insert(key, path.into());
            self.save()?;
            return Err(error);
        }
        Ok(())
    }
}

fn bind(dir: &Path, path: &str) -> io::Result<String> {
    if project_file(dir, path).is_none() {
        return Err(io::ErrorKind::NotFound.into());
    }
    if let Some(key) = existing(dir, path)? {
        return Ok(key);
    }
    let mut edit = Edit::begin(dir)?;
    if let Some(key) = edit.key(path) {
        return Ok(key);
    }
    let extension = Path::new(path).extension().and_then(|s| s.to_str());
    let key = loop {
        let mut key = format!("{}{:x}", index::prefix(), fastrand::u128(..));
        if let Some(ext) = extension {
            key.push('.');
            key.push_str(ext);
        }
        if !edit.table.contains_key(&key) {
            break key;
        }
    };
    Arc::make_mut(&mut edit.table).insert(key.clone(), path.into());
    edit.save()?;
    Ok(key)
}

pub(crate) fn reference(s: &EditorSession, path: &str) -> Option<String> {
    if !path.starts_with(project_prefix())
        || path.starts_with(index::prefix())
        || super::kind(path) == 0
        || s.is_playing()
    {
        return Some(path.into());
    }
    match bind(&root(s)?, path) {
        Ok(key) => Some(key),
        Err(error) => {
            s.error(error.to_string());
            None
        }
    }
}

#[cfg(test)]
mod tests;

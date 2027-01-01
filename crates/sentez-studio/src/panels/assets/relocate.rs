//! Stage destination files before switching the scene and resource index to a new path.
use super::files::{import, is_model};
use sentez_types::asset_id::{index, project_directory, project_file, project_prefix, valid_name};
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

#[derive(Default)]
pub(super) struct Staged {
    created: Vec<PathBuf>,
}

impl Drop for Staged {
    fn drop(&mut self) {
        for path in self.created.iter().rev() {
            let _ = fs::remove_file(path);
        }
    }
}

fn destination(root: &Path, relative: &str) -> io::Result<PathBuf> {
    let (folder, name) = relative.rsplit_once('/').unwrap_or(("", relative));
    if relative.starts_with('/')
        || !valid_name(name)
        || index::reserved(name)
        || name.ends_with([' ', '.'])
        || name.chars().any(char::is_control)
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let parent = project_directory(root, folder).ok_or(io::ErrorKind::NotFound)?;
    Ok(parent.join(name))
}

fn read_limited(path: &Path, limit: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    fs::File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > limit {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    Ok(bytes)
}

impl Staged {
    pub(super) fn prepare(root: &Path, source: &Path, relative: &str) -> io::Result<Self> {
        let target = destination(root, relative)?;
        let from = source.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let to = target.parent().ok_or(io::ErrorKind::InvalidInput)?;
        let name = target
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or(io::ErrorKind::InvalidInput)?;
        if target.try_exists()? {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        if !source
            .extension()
            .zip(target.extension())
            .is_some_and(|(a, b)| a.eq_ignore_ascii_case(b))
        {
            return Err(io::ErrorKind::InvalidInput.into());
        }
        let mut staged = Self::default();
        if is_model(name) && from != to {
            let limit = sentez_render::mesh_byte_limit();
            let data = read_limited(source, limit)?;
            let mesh = sentez_render::prepare_project_import(from, name, &data)
                .map_err(io::Error::other)?;
            let mut remaining = limit - data.len();
            for dependency in mesh.dependencies() {
                let id = format!("{}{dependency}", project_prefix());
                let file = project_file(from, &id).ok_or(io::ErrorKind::NotFound)?;
                let bytes = read_limited(&file, remaining)?;
                remaining -= bytes.len();
                let output = destination(to, dependency)?;
                if output.try_exists()? {
                    let existing = project_file(to, &id).ok_or(io::ErrorKind::InvalidInput)?;
                    if read_limited(&existing, bytes.len())? != bytes {
                        return Err(io::ErrorKind::AlreadyExists.into());
                    }
                } else {
                    staged.write(output, &bytes)?;
                }
            }
            // A future cache entry must use stamps from the new directory.
            staged.write(target, &data)?;
        } else {
            import(to, name, &fs::read(source)?)?;
            staged.created.push(target);
        }
        Ok(staged)
    }

    fn write(&mut self, path: PathBuf, data: &[u8]) -> io::Result<()> {
        let mut file = fs::File::create_new(&path)?;
        self.created.push(path);
        file.write_all(data)
    }

    pub(super) fn commit(mut self) {
        self.created.clear();
    }
}

#[cfg(test)]
mod tests;

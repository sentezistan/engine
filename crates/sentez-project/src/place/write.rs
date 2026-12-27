use super::*;

/// A file that cannot be read back is never produced: a value JSON cannot hold or a tree
/// deeper than the parser accepts would otherwise replace a good file with a lost one.
pub(super) fn readable(json: String) -> Result<String, ProjectError> {
    match serde_json::from_str::<PlaceFile>(&json) {
        Ok(_) => Ok(json),
        Err(source) => {
            let lines: Vec<&str> = json.lines().collect();
            let at = source
                .line()
                .saturating_sub(1)
                .min(lines.len().saturating_sub(1));
            let indent = |l: &str| l.len() - l.trim_start().len();
            let mut depth = lines.get(at).map_or(0, |l| indent(l));
            let mut chain: Vec<&str> = lines.get(at).copied().into_iter().collect();
            for l in lines[..at].iter().rev() {
                if indent(l) < depth {
                    depth = indent(l);
                    chain.push(l.trim().trim_end_matches(['{', '[', ' ']));
                }
            }
            chain.reverse();
            let line = chain.join(" > ");
            Err(ProjectError::Unreadable { line, source })
        }
    }
}

pub(super) fn atomic_write(
    path: &Path,
    write: impl FnOnce(&mut std::fs::File) -> io::Result<()>,
    replace: impl FnOnce(NamedTempFile, &Path) -> io::Result<()>,
) -> io::Result<()> {
    let dir = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let mut tmp = temp_file(dir, path)?;
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    replace(tmp, path)
}

/// The file that will replace `path`. A temporary file is private by default, which the rename
/// would hand on to the saved place: create it like any new file (the umask applies) and give it
/// the permissions of the file being replaced.
#[cfg(unix)]
fn temp_file(dir: &Path, path: &Path) -> io::Result<NamedTempFile> {
    let tmp = tempfile::Builder::new().make_in(dir, |p| {
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(p)
    })?;
    match std::fs::metadata(path) {
        Ok(existing) => tmp.as_file().set_permissions(existing.permissions())?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    Ok(tmp)
}

#[cfg(not(unix))]
fn temp_file(dir: &Path, _: &Path) -> io::Result<NamedTempFile> {
    NamedTempFile::new_in(dir)
}

pub(super) fn persist(tmp: NamedTempFile, path: &Path) -> io::Result<()> {
    tmp.persist(path).map(|_| ()).map_err(|e| e.error)
}

pub(super) fn save_json(path: &Path, json: String) -> Result<(), ProjectError> {
    atomic_write(path, |f| f.write_all(json.as_bytes()), persist)?;
    Ok(())
}

pub fn save(dm: &DataModel, path: &Path) -> Result<(), ProjectError> {
    save_json(path, to_json(dm)?)
}

pub fn save_selection(dm: &DataModel, ids: &[InstanceId], path: &Path) -> Result<(), ProjectError> {
    save_json(path, selection_to_json(dm, ids)?)
}

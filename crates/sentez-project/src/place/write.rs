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
    let mut tmp = NamedTempFile::new_in(dir)?;
    write(tmp.as_file_mut())?;
    tmp.as_file().sync_all()?;
    replace(tmp, path)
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

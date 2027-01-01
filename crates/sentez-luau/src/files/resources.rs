//! Read-only project assets. No host path or OS error is exposed to a script.
use super::{valid, Reply, Request, Result, POLICY};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

fn linked(metadata: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        metadata.file_attributes() & REPARSE_POINT != 0
    }
    #[cfg(not(windows))]
    {
        metadata.is_symlink()
    }
}

fn resolve(root: &Path, key: &str) -> Option<PathBuf> {
    let mut path = root.to_owned();
    if linked(&path.symlink_metadata().ok()?) {
        return None;
    }
    for part in key.split('/').filter(|s| !s.is_empty()) {
        path.push(part);
        if linked(&path.symlink_metadata().ok()?) {
            return None;
        }
    }
    let path = path.canonicalize().ok()?;
    path.starts_with(root.canonicalize().ok()?).then_some(path)
}

pub(super) fn request(root: Option<&Path>, key: &str, op: Request<'_>) -> Result<Reply> {
    let p = &*POLICY;
    if matches!(op, Request::Write(_) | Request::Create) {
        return Err(&p.read_only);
    }
    let path = root.and_then(|dir| resolve(dir, key));
    if matches!(op, Request::Exists) {
        return Ok(Reply::Found(path.is_some() || key.is_empty()));
    }
    if path.is_none() && key.is_empty() && matches!(op, Request::List) {
        return Ok(Reply::Entries(Vec::new()));
    }
    let path = path.ok_or(p.missing.as_str())?;
    let error = p.unavailable.as_str();
    match op {
        Request::Read if path.is_file() => {
            let mut bytes = Vec::new();
            fs::File::open(path)
                .map_err(|_| error)?
                .take((p.file_bytes + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| error)?;
            if bytes.len() > p.file_bytes {
                return Err(&p.limit);
            }
            String::from_utf8(bytes)
                .map(Reply::Text)
                .map_err(|_| p.encoding.as_str())
        }
        Request::List if path.is_dir() => {
            let mut names = Vec::new();
            for entry in fs::read_dir(path).map_err(|_| error)? {
                let entry = entry.map_err(|_| error)?;
                let Ok(name) = entry.file_name().into_string() else {
                    continue;
                };
                let meta = entry.path().symlink_metadata().map_err(|_| error)?;
                if valid(&name) && !linked(&meta) && (meta.is_file() || meta.is_dir()) {
                    names.push(name);
                }
                if names.len() > p.max_entries {
                    return Err(&p.limit);
                }
            }
            names.sort_unstable();
            Ok(Reply::Entries(names))
        }
        _ => Err(&p.conflict),
    }
}

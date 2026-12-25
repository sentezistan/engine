use super::*;
use std::collections::HashSet;

#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows_sys::Win32::System::Com::CoTaskMemFree;
    use windows_sys::Win32::UI::Shell::{FOLDERID_Documents, SHGetKnownFolderPath};

    // The shell knows about redirected and OneDrive-backed Documents folders.
    let mut raw = std::ptr::null_mut();
    unsafe {
        let status = SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &mut raw);
        if raw.is_null() {
            return None;
        }
        let path = (status >= 0).then(|| {
            let mut len = 0;
            while *raw.add(len) != 0 {
                len += 1;
            }
            PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(raw, len)))
        });
        CoTaskMemFree(raw.cast());
        path
    }
}

#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let dirs = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
        .join("user-dirs.dirs");
    if let Ok(text) = fs::read_to_string(dirs) {
        if let Some(dir) = text
            .lines()
            .find_map(|l| l.trim().strip_prefix("XDG_DOCUMENTS_DIR="))
        {
            let dir = dir.trim_matches('"');
            if let Ok(relative) = Path::new(dir).strip_prefix("$HOME") {
                return Some(home.join(relative));
            }
            if Path::new(dir).is_absolute() {
                return Some(dir.into());
            }
        }
    }
    Some(home.join(&crate::config::editor_defaults().documents_fallback))
}

pub fn library_root() -> io::Result<PathBuf> {
    let cfg = crate::config::editor_defaults();
    documents()
        .filter(|p| p.is_absolute())
        .map(|p| p.join(&cfg.projects_directory))
        .ok_or_else(|| io::Error::other(crate::config::home().no_documents.as_str()))
}

/// Combine projects on disk with existing external projects, newest scene first.
pub fn projects(root: Option<&Path>, recent: &[PathBuf]) -> Vec<PathBuf> {
    let local = root
        .and_then(|p| fs::read_dir(p).ok())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path());
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for path in local.chain(recent.iter().cloned()) {
        let Ok(file) = resolve(&path) else { continue };
        let Ok(key) = file.canonicalize() else {
            continue;
        };
        if seen.insert(key) {
            let modified = file.metadata().and_then(|m| m.modified()).ok();
            entries.push((std::cmp::Reverse(modified), path));
        }
    }
    entries.sort();
    entries.into_iter().map(|(_, p)| p).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn discovers_unlisted_projects_and_deduplicates_recent_places() {
        let dir = tempfile::tempdir().unwrap();
        let dm = DataModel::new(sentez_reflection::embedded());
        let root = create(dir.path(), "Örnek", &dm, None).unwrap();
        fs::create_dir(dir.path().join("unrelated")).unwrap();
        let recent = [
            resolve(&root).unwrap(),
            root.clone(),
            dir.path().join("missing"),
        ];
        let list = projects(Some(dir.path()), &recent);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].canonicalize().unwrap(), root);
        assert_eq!(projects(Some(dir.path()), &[]), list);
        assert!(create(dir.path(), "Örnek", &dm, None).is_err());
        assert!(create(dir.path(), "../escape", &dm, None).is_err());
    }
}

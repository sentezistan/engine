//! A bounded directory tree persisted as one atomically replaced file per mount.
use super::{Reply, Request, Result, POLICY};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::{env, fs};

pub(super) fn storage_root() -> Option<PathBuf> {
    let location = if cfg!(windows) {
        env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else {
        env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(&POLICY.home_data)))
    };
    location
        .filter(|p| p.is_absolute())
        .map(|p| p.join(&POLICY.directory))
}

#[derive(Default, Serialize, Deserialize)]
struct Tree {
    owner: String,
    // Directories have no payload. The root is implicit.
    entries: BTreeMap<String, Option<String>>,
}

#[derive(Default)]
pub(super) struct Volume {
    path: Option<PathBuf>,
    tree: Tree,
    lock: Option<fs::File>,
    unavailable: bool,
}

impl Volume {
    pub(super) fn persistent(root: Option<&Path>, host: &str, source: &Path, prefix: &str) -> Self {
        let owner = format!("{host}:{source:?}:{prefix}");
        // The checksum locates a candidate. The full owner must match on load.
        let hash = crc32fast::hash(owner.as_bytes());
        let path = root.map(|r| r.join(host).join(format!("{hash:x}")));
        Self {
            path,
            tree: Tree {
                owner,
                ..Tree::default()
            },
            unavailable: root.is_none(),
            lock: None,
        }
    }

    fn load(&mut self) -> Result<()> {
        if self.unavailable {
            return Err(&POLICY.unavailable);
        }
        let Some(path) = &self.path else {
            return Ok(());
        };
        if self.lock.is_some() {
            return Ok(());
        }
        let error = POLICY.unavailable.as_str();
        // Keep the lock on a sibling because each successful write replaces the data file.
        fs::create_dir_all(path.parent().ok_or(error)?).map_err(|_| error)?;
        let lock = fs::File::options()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path.with_extension("lock"))
            .map_err(|_| error)?;
        lock.try_lock().map_err(|_| error)?;
        if path.try_exists().map_err(|_| error)? {
            let mut bytes = Vec::new();
            let limit = POLICY.volume_bytes;
            fs::File::open(path)
                .map_err(|_| error)?
                .take((limit + 1) as u64)
                .read_to_end(&mut bytes)
                .map_err(|_| error)?;
            if bytes.len() > limit {
                return Err(&POLICY.limit);
            }
            let tree: Tree = serde_json::from_slice(&bytes).map_err(|_| error)?;
            if tree.owner != self.tree.owner
                || tree.entries.len() > POLICY.max_entries
                || tree.entries.values().flatten().any(|s| s.len() > POLICY.file_bytes)
            {
                return Err(error);
            }
            self.tree = tree;
        }
        self.lock = Some(lock);
        Ok(())
    }

    fn persist(&self) -> Result<()> {
        let error = POLICY.unavailable.as_str();
        let bytes = serde_json::to_vec(&self.tree).map_err(|_| error)?;
        if bytes.len() > POLICY.volume_bytes {
            return Err(&POLICY.limit);
        }
        let Some(path) = &self.path else {
            return Ok(());
        };
        let dir = path.parent().ok_or(error)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(|_| error)?;
        tmp.write_all(&bytes).map_err(|_| error)?;
        tmp.as_file().sync_all().map_err(|_| error)?;
        tmp.persist(path).map_err(|_| error)?;
        Ok(())
    }

    fn directory(&self, path: &str) -> bool {
        path.is_empty() || matches!(self.tree.entries.get(path), Some(None))
    }

    pub(super) fn request(&mut self, key: &str, request: Request<'_>) -> Result<Reply> {
        self.load()?;
        let entries = &self.tree.entries;
        let p = &*POLICY;
        match request {
            Request::Exists => Ok(Reply::Found(key.is_empty() || entries.contains_key(key))),
            Request::Read => entries
                .get(key)
                .and_then(Option::as_ref)
                .cloned()
                .map(Reply::Text)
                .ok_or(p.missing.as_str()),
            Request::List => {
                if !self.directory(key) {
                    return Err(&p.missing);
                }
                let names = entries.keys().filter_map(|path| {
                    let (dir, name) = path.rsplit_once('/').unwrap_or(("", path));
                    if dir == key {
                        Some(name.to_owned())
                    } else {
                        None
                    }
                });
                Ok(Reply::Entries(names.collect()))
            }
            Request::Create => {
                let mut added = Vec::new();
                let mut path = key;
                while !self.directory(path) {
                    if entries.contains_key(path) {
                        return Err(&p.conflict);
                    }
                    added.push(path);
                    path = path.rsplit_once('/').map_or("", |(dir, _)| dir);
                }
                if added.is_empty() {
                    return Ok(Reply::Done);
                }
                if entries.len() + added.len() > p.max_entries {
                    return Err(&p.limit);
                }
                for dir in &added {
                    self.tree.entries.insert((*dir).to_owned(), None);
                }
                if let Err(e) = self.persist() {
                    for dir in added {
                        self.tree.entries.remove(dir);
                    }
                    return Err(e);
                }
                Ok(Reply::Done)
            }
            Request::Write(text) => {
                if self.directory(key) {
                    return Err(&p.conflict);
                }
                if let Some((dir, _)) = key.rsplit_once('/') {
                    if !self.directory(dir) {
                        return Err(&p.missing);
                    }
                }
                if text.len() > p.file_bytes
                    || (entries.len() >= p.max_entries && !entries.contains_key(key))
                {
                    return Err(&p.limit);
                }
                if entries.get(key).and_then(Option::as_deref) == Some(text) {
                    return Ok(Reply::Done);
                }
                let old = self.tree.entries.insert(key.into(), Some(text.into()));
                if let Err(e) = self.persist() {
                    if let Some(previous) = old {
                        self.tree.entries.insert(key.into(), previous);
                    } else {
                        self.tree.entries.remove(key);
                    }
                    return Err(e);
                }
                Ok(Reply::Done)
            }
        }
    }
}

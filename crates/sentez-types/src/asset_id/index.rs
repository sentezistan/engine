//! Portable ID-to-project-path mappings shared by Studio, the player and export validation.
use super::{project_prefix, valid_name};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::SystemTime;

pub type Table = BTreeMap<String, String>;

#[derive(serde::Deserialize)]
struct Policy {
    prefix: String,
    file: String,
    lock: String,
    max_bytes: usize,
}

static POLICY: LazyLock<Policy> = LazyLock::new(|| {
    toml::from_str(include_str!("../../../../data/config/engine/resource_index.toml"))
        .expect(stringify!(POLICY))
});

pub fn limit() -> usize {
    POLICY.max_bytes
}

pub fn prefix() -> &'static str {
    &POLICY.prefix
}

pub fn filename() -> &'static str {
    &POLICY.file
}

pub fn lock_name() -> &'static str {
    &POLICY.lock
}

pub fn reserved(name: &str) -> bool {
    name.eq_ignore_ascii_case(filename()) || name.eq_ignore_ascii_case(lock_name())
}

struct Snapshot {
    path: PathBuf,
    modified: SystemTime,
    bytes: u64,
    table: Arc<Table>,
}

// Keep only the most recently used project. No disk access under the cache lock.
static CACHE: Mutex<Option<Snapshot>> = Mutex::new(None);

pub fn invalidate() {
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn validate(table: &Table) -> io::Result<()> {
    let mut paths = HashSet::new();
    for (id, target) in table {
        let key = id.strip_prefix(prefix()).ok_or(io::ErrorKind::InvalidData)?;
        let path = target
            .strip_prefix(project_prefix())
            .ok_or(io::ErrorKind::InvalidData)?;
        if !valid_name(key)
            || !path.split('/').all(valid_name)
            || reserved(path)
            || !paths.insert(path)
        {
            return Err(io::ErrorKind::InvalidData.into());
        }
    }
    Ok(())
}

pub fn load(root: &Path) -> io::Result<Arc<Table>> {
    let path = root.join(filename());
    let meta = match path.symlink_metadata() {
        Ok(meta) if meta.is_file() && !root.is_symlink() => meta,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Arc::default()),
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    let path = path.canonicalize()?;
    let modified = meta.modified()?;
    let bytes = meta.len();
    if let Some(hit) = CACHE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        if hit.path == path && hit.modified == modified && hit.bytes == bytes {
            return Ok(hit.table.clone());
        }
    }
    let mut contents = String::new();
    fs::File::open(&path)?
        .take(limit() as u64 + 1)
        .read_to_string(&mut contents)?;
    if contents.len() > limit() {
        return Err(io::ErrorKind::FileTooLarge.into());
    }
    let table: Table = toml::from_str(&contents).map_err(io::Error::other)?;
    validate(&table)?;
    let table = Arc::new(table);
    *CACHE.lock().unwrap_or_else(|e| e.into_inner()) = Some(Snapshot {
        path,
        modified,
        bytes,
        table: table.clone(),
    });
    Ok(table)
}

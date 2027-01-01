//! Cache decoded models together with every external file the importer requested.
use super::{decode_mesh, mesh_byte_limit, MeshResult, SkinnedAsset, POLICY};
use sentez_import::ImportContext;
use sentez_types::asset_id::{project_file, project_prefix};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant, SystemTime};

type Stamp = (PathBuf, Option<SystemTime>, u64);

fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    Some((path.to_owned(), meta.modified().ok(), meta.len()))
}

#[derive(Default)]
struct Dependencies(HashMap<String, Option<Stamp>>);

impl Dependencies {
    fn current(&self, dir: &Path) -> bool {
        self.0.iter().all(|(id, previous)| {
            let now = project_file(dir, id).and_then(|path| stamp(&path));
            now == *previous
        })
    }
}

fn decode_project(dir: &Path, name: &str, bytes: &[u8]) -> (MeshResult, Dependencies) {
    let dependencies = RefCell::new(Dependencies::default());
    let remaining = Cell::new(mesh_byte_limit().saturating_sub(bytes.len()));
    let resolve = |uri: &str| {
        let relative = uri.trim_start_matches("./");
        let id = format!("{}{relative}", project_prefix());
        let path = project_file(dir, &id);
        // Missing files matter too. Adding one must invalidate a cached failure.
        let version = path.as_deref().and_then(stamp);
        dependencies.borrow_mut().0.insert(id, version);
        let file = std::fs::File::open(path?).ok()?;
        let budget = remaining.get();
        if file.metadata().ok()?.len() > budget as u64 {
            return None;
        }
        let mut data = Vec::new();
        file.take(budget as u64 + 1).read_to_end(&mut data).ok()?;
        remaining.set(budget.checked_sub(data.len())?);
        Some(data)
    };
    let result = decode_mesh(
        name,
        bytes,
        ImportContext {
            resolver: Some(&resolve),
        },
    );
    (result, dependencies.into_inner())
}

/// Validate a model for immediate use without populating the shared cache.
pub fn prepare_project_mesh(dir: &Path, name: &str, bytes: &[u8]) -> MeshResult {
    decode_project(dir, name, bytes).0
}

/// Preserve dependency versions between validation and the final successful file write.
pub struct PreparedMesh {
    asset: Arc<SkinnedAsset>,
    dependencies: Dependencies,
}

pub fn prepare_project_import(dir: &Path, name: &str, bytes: &[u8]) -> Result<PreparedMesh, String> {
    let (asset, dependencies) = decode_project(dir, name, bytes);
    Ok(PreparedMesh {
        asset: asset?,
        dependencies,
    })
}

impl PreparedMesh {
    /// Relative external files requested by this model, including missing dependencies.
    pub fn dependencies(&self) -> impl Iterator<Item = &str> {
        self.dependencies
            .0
            .keys()
            .filter_map(|id| id.strip_prefix(project_prefix()))
    }

    pub fn cache(self, path: &Path) {
        if let Some(key) = stamp(path) {
            remember(key, Ok(self.asset), self.dependencies);
        }
    }
}

pub fn cache_mesh(path: &Path, asset: Arc<SkinnedAsset>) {
    PreparedMesh {
        asset,
        dependencies: Dependencies::default(),
    }
    .cache(path);
}

struct Entry {
    asset: MeshResult,
    dependencies: Arc<Dependencies>,
    checked: Instant,
    used: Instant,
    bytes: usize,
}

static MESHES: LazyLock<Mutex<HashMap<Stamp, Entry>>> = LazyLock::new(Default::default);

fn remember(key: Stamp, asset: MeshResult, dependencies: Dependencies) {
    let bytes = asset.as_ref().map_or(0, |a| a.bytes());
    let now = Instant::now();
    let entry = Entry {
        asset,
        dependencies: Arc::new(dependencies),
        checked: now,
        used: now,
        bytes,
    };
    let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
    cache.retain(|k, _| k.0 != key.0);
    cache.insert(key, entry);
    let mut total = cache.values().map(|v| v.bytes).sum::<usize>();
    while cache.len() > POLICY.entries || total > POLICY.cpu_bytes {
        let Some(old) = cache
            .iter()
            .filter(|(_, v)| v.asset.as_ref().map_or(true, |a| Arc::strong_count(a) == 1))
            .min_by_key(|(_, v)| v.used)
            .map(|(k, _)| k.clone())
        else {
            break;
        };
        total -= cache.remove(&old).unwrap().bytes;
    }
}

fn lookup(key: &Stamp) -> Option<MeshResult> {
    let dependencies = {
        let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
        let entry = cache.get_mut(key)?;
        entry.used = Instant::now();
        if entry.dependencies.0.is_empty()
            || entry.checked.elapsed() < Duration::from_millis(POLICY.refresh_ms)
        {
            return Some(entry.asset.clone());
        }
        entry.dependencies.clone()
    };
    // Do not hold the global cache lock across filesystem calls.
    let current = dependencies.current(key.0.parent()?);
    let mut cache = MESHES.lock().unwrap_or_else(|e| e.into_inner());
    let entry = cache.get_mut(key)?;
    if Arc::ptr_eq(&entry.dependencies, &dependencies) {
        if !current {
            cache.remove(key);
            return None;
        }
        entry.checked = Instant::now();
    }
    Some(entry.asset.clone())
}

pub(super) fn cached_asset(root: &Path, id: &str) -> Option<Arc<SkinnedAsset>> {
    let key = stamp(&project_file(root, id)?)?;
    lookup(&key)?.ok()
}

pub(super) fn load_project_asset(root: &Path, content: &str) -> MeshResult {
    let missing = || {
        format!(
            "{} {content}",
            sentez_types::text::get("studio_assets.missing_model")
        )
    };
    let path = project_file(root, content).ok_or_else(missing)?;
    let key = stamp(&path).ok_or_else(missing)?;
    if key.2 > mesh_byte_limit() as u64 {
        return Err(sentez_import::ImportError::TooLarge {
            size: key.2 as usize,
            limit: mesh_byte_limit(),
        }
        .to_string());
    }
    if let Some(hit) = lookup(&key) {
        return hit;
    }
    let (asset, dependencies) = decode_project(
        path.parent().ok_or_else(missing)?,
        path.file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(missing)?,
        &std::fs::read(&path).map_err(|e| e.to_string())?,
    );
    remember(key, asset.clone(), dependencies);
    asset
}

#[cfg(test)]
mod tests;

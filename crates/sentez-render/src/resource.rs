//! Canonical file versions shared by model, image and upload caches.
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(crate) type Stamp = (PathBuf, Option<SystemTime>, u64);

pub(crate) fn stamp(path: &Path) -> Option<Stamp> {
    let meta = path.metadata().ok()?;
    Some((path.to_owned(), meta.modified().ok(), meta.len()))
}

pub(crate) fn version(root: Option<&Path>, id: &str) -> Option<Stamp> {
    let path = sentez_types::asset_id::project_file(root?, id)?;
    stamp(&path)
}

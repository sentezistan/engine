//! Clips shipped in `data/animations/`, parsed on first use.
use crate::{Clip, SETTINGS};
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock, Mutex},
};

include!(concat!(env!("OUT_DIR"), "/clip_files.rs"));

static CACHE: LazyLock<Mutex<HashMap<String, Arc<Clip>>>> = LazyLock::new(Default::default);

pub fn names() -> impl Iterator<Item = &'static str> {
    FILES.iter().map(|(n, _)| *n)
}

pub fn id_of(name: &str) -> String {
    format!("{}{name}", SETTINGS.library.id_prefix)
}

pub fn name_of_id(id: &str) -> Option<&str> {
    id.strip_prefix(SETTINGS.library.id_prefix.as_str())
}

pub fn load(name: &str) -> Option<Arc<Clip>> {
    let mut cache = CACHE.lock().ok()?;
    if let Some(c) = cache.get(name) {
        return Some(c.clone());
    }
    let (_, text) = FILES.iter().find(|(n, _)| *n == name)?;
    let clip = Arc::new(Clip::from_toml(text).ok()?);
    cache.insert(name.to_owned(), clip.clone());
    Some(clip)
}

/// Clip for an `AnimationId`; `None` when it is not a shipped clip.
pub fn resolve(id: &str) -> Option<Arc<Clip>> {
    load(name_of_id(id)?)
}

//! Share decoded pixels across graphics contexts and Studio preview workers.
use crate::mesh_part::POLICY;
use crate::resource::{version, Stamp};
use image::RgbaImage;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex, OnceLock};
use std::time::Instant;

#[derive(Clone, Eq, Hash, PartialEq)]
enum Key {
    Builtin(&'static str),
    File(Stamp),
}

type Pixels = Arc<RgbaImage>;
type Slot = Arc<OnceLock<Option<Pixels>>>;

struct Entry {
    used: Instant,
    slot: Slot,
    bytes: Option<usize>,
}

#[derive(Default)]
struct Store {
    entries: HashMap<Key, Entry>,
    bytes: usize,
}

impl Store {
    fn reserve(&mut self, key: &Key) -> Slot {
        let now = Instant::now();
        let entry = self.entries.entry(key.clone()).or_insert_with(|| Entry {
            used: now,
            slot: Slot::default(),
            bytes: None,
        });
        entry.used = now;
        entry.slot.clone()
    }

    fn account(&mut self, key: &Key, slot: &Slot, bytes: usize, budget: usize, count: usize) {
        let Some(entry) = self.entries.get_mut(key) else {
            return;
        };
        if entry.bytes.is_some() || !Arc::ptr_eq(&entry.slot, slot) {
            return;
        }
        if bytes == 0 || bytes > budget {
            self.entries.remove(key);
            return;
        }
        entry.bytes = Some(bytes);
        self.bytes += bytes;
        while self.bytes > budget || self.entries.len() > count {
            let Some(old) = self
                .entries
                .iter()
                .filter(|(_, entry)| entry.bytes.is_some())
                .min_by_key(|(_, entry)| entry.used)
                .map(|(key, _)| key.clone())
            else {
                break;
            };
            self.bytes -= self.entries.remove(&old).unwrap().bytes.unwrap_or_default();
        }
    }
}

static STORE: LazyLock<Mutex<Store>> = LazyLock::new(Default::default);

/// Return shared RGBA pixels. Each file version is decoded outside the global lock.
pub fn shared_image(id: &str, assets: Option<&Path>) -> Option<Arc<RgbaImage>> {
    at_version(id, version(assets, id))
}

pub(crate) fn at_version(id: &str, stamp: Option<Stamp>) -> Option<Arc<RgbaImage>> {
    let key = if id.starts_with(sentez_types::asset_id::project_prefix()) {
        Key::File(stamp?)
    } else {
        Key::Builtin(crate::BUILTINS.iter().find(|entry| entry.0 == id)?.0)
    };
    let slot = STORE.lock().unwrap_or_else(|e| e.into_inner()).reserve(&key);
    if let Some(hit) = slot.get() {
        return hit.clone();
    }
    let pixels = slot.get_or_init(|| {
        let decoded = match &key {
            Key::Builtin(name) => crate::decal::load_image(name, None)?,
            Key::File(stamp) => crate::decal::decode_file(&stamp.0)?,
        };
        Some(Arc::new(decoded.into_rgba8()))
    });
    let bytes = pixels.as_ref().map_or(0, |data| data.as_raw().len());
    STORE.lock().unwrap_or_else(|e| e.into_inner()).account(
        &key,
        &slot,
        bytes,
        POLICY.image_cpu_bytes,
        POLICY.entries,
    );
    pixels.clone()
}

#[cfg(test)]
mod tests;

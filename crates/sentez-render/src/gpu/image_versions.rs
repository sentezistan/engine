//! Track only live project uploads. Embedded textures never need to poll the disk.
use crate::resource::{version, Stamp};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(Default)]
pub(super) struct Versions {
    files: HashMap<String, Option<Stamp>>,
    checked: Option<Instant>,
}

impl Versions {
    pub fn load(&mut self, root: Option<&Path>, id: &str) -> Option<Arc<image::RgbaImage>> {
        let stamp = version(root, id);
        if id.starts_with(sentez_types::asset_id::project_prefix()) {
            self.files.insert(id.into(), stamp.clone());
            self.checked.get_or_insert_with(Instant::now);
        }
        crate::image_store::at_version(id, stamp)
    }

    pub fn refresh(&mut self, root: Option<&Path>, mut remove: impl FnMut(&str)) {
        if self.files.is_empty() {
            return;
        }
        let interval = Duration::from_millis(crate::mesh_part::POLICY.refresh_ms);
        if self.checked.is_some_and(|time| time.elapsed() < interval) {
            return;
        }
        self.checked = Some(Instant::now());
        self.files.retain(|id, stamp| {
            if version(root, id) == *stamp {
                return true;
            }
            remove(id);
            false
        });
    }

    pub fn forget(&mut self, id: &str) {
        self.files.remove(id);
    }
}

#[cfg(test)]
mod tests;

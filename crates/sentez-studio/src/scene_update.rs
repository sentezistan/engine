//! Keeps the extracted render scene in step with the DataModel without re-walking it every frame.

use crate::scene_texture::{part_hash, scene_key_with};
use sentez_dom::DataModel;
use sentez_render::{Extractor, Scene};
use std::time::Instant;

/// A scene plus its content key, borrowed for one paint call.
pub struct SceneView<'a> {
    pub scene: &'a Scene,
    pub key: u64,
}

/// Re-extracts only when [`DataModel::revision`] moved.
#[derive(Default)]
pub struct SceneCache {
    revision: Option<u64>,
    epoch: u64,
    path: Option<std::path::PathBuf>,
    assets: Option<std::path::PathBuf>,
    scene: Scene,
    key: u64,
    extractor: Extractor,
    hashes: std::collections::HashMap<sentez_types::InstanceId, u64>,
}

impl SceneCache {
    pub fn project(&mut self, epoch: u64, path: Option<&std::path::Path>) {
        if self.epoch != epoch || self.path.as_deref() != path {
            self.path = path.map(ToOwned::to_owned);
            self.revision = None;
            self.epoch = epoch;
            self.extractor = Extractor::default();
            self.assets = path.map(sentez_project::pack::assets_beside);
        }
    }
    pub fn assets(&self) -> Option<&std::path::Path> {
        self.assets.as_deref()
    }

    pub fn refresh_live(&mut self, dm: &DataModel, ctx: &egui::Context) -> bool {
        self.extractor.set_assets(self.assets.clone());
        let (updated, delay) = self.extractor.poll_models();
        if updated {
            self.revision = None;
        }
        let changed = self.refresh(dm);
        if let Some(wait) = delay {
            ctx.request_repaint_after(wait);
        }
        if changed && self.assets.is_some() {
            ctx.request_repaint();
        }
        changed
    }
    /// Returns true when the scene was rebuilt.
    pub fn refresh(&mut self, dm: &DataModel) -> bool {
        if self.revision == Some(dm.revision()) {
            return false;
        }
        self.extractor.set_assets(self.assets.clone());
        self.extractor.refresh(dm, &mut self.scene);
        self.scene.sky_settings.assets.clone_from(&self.assets);
        match self.extractor.recomputed() {
            Some(ids) => ids.iter().for_each(|id| {
                self.hashes.remove(id);
            }),
            None => self.hashes.clear(),
        }
        let hashes = &mut self.hashes;
        self.key = scene_key_with(&self.scene, |p| {
            if self.extractor.is_link(p.id) {
                return part_hash(p);
            }
            *hashes.entry(p.id).or_insert_with(|| part_hash(p))
        });
        if hashes.len() > self.scene.parts.len().saturating_mul(2) {
            let alive: std::collections::HashSet<_> =
                self.scene.cpu_parts().map(|p| p.id).collect();
            hashes.retain(|id, _| alive.contains(id));
        }
        self.revision = Some(dm.revision());
        true
    }

    pub fn scene(&self) -> &Scene {
        &self.scene
    }

    pub fn view(&self) -> SceneView<'_> {
        SceneView {
            scene: &self.scene,
            key: self.key,
        }
    }
}

/// Milliseconds one idle frame spends on scene change detection.
pub fn idle_cost_ms(dm: &DataModel, cache: &mut SceneCache) -> f32 {
    cache.refresh(dm);
    let started = Instant::now();
    let runs = crate::config::measurement().idle_samples;
    let mut rebuilt = false;
    for _ in 0..runs {
        rebuilt |= cache.refresh(dm);
    }
    std::hint::black_box(rebuilt);
    started.elapsed().as_secs_f32() * 1000.0 / runs as f32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport::camera_sync::CameraSync;
    use sentez_render::Camera;
    use sentez_types::Variant;

    fn place() -> (DataModel, sentez_types::InstanceId) {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service("Workspace").unwrap();
        let part = dm.create("Part").unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        (dm, part)
    }

    #[test]
    fn an_unchanged_model_is_not_extracted_again() {
        let (dm, _) = place();
        let mut cache = SceneCache::default();
        assert!(cache.refresh(&dm));
        assert!(!cache.refresh(&dm));
        assert_eq!(cache.scene().parts.len(), 1);
    }

    #[test]
    fn a_property_change_rebuilds_the_scene_and_changes_its_key() {
        let (mut dm, part) = place();
        let mut cache = SceneCache::default();
        cache.refresh(&dm);
        let key = cache.view().key;
        let color = Variant::Color3(sentez_types::Color3 {
            r: 1.0,
            g: 0.0,
            b: 0.0,
        });
        dm.set_property(part, "Color", color).unwrap();
        assert!(cache.refresh(&dm));
        assert_ne!(cache.view().key, key);
    }

    #[test]
    fn the_incremental_key_equals_the_key_of_the_whole_scene() {
        let (mut dm, part) = place();
        let ws = dm.find_service("Workspace").unwrap();
        let mut cache = SceneCache::default();
        cache.refresh(&dm);
        for i in 0..6 {
            let extra = dm.create("Part").unwrap();
            dm.set_parent(extra, Some(ws)).unwrap();
            dm.set_property(
                part,
                "Position",
                Variant::Vector3(sentez_types::Vector3::new(i as f32, 0.0, 0.0)),
            )
            .unwrap();
            cache.refresh(&dm);
            assert_eq!(
                cache.view().key,
                crate::scene_texture::scene_key(cache.scene())
            );
        }
    }

    #[test]
    fn moving_the_editor_camera_does_not_rebuild_the_scene() {
        let (mut dm, _) = place();
        let mut cache = SceneCache::default();
        let mut sync = CameraSync::default();
        let mut camera = Camera::default();
        sync.sync(&mut dm, &mut camera);
        cache.refresh(&dm);
        camera.eye.x += 10.0;
        sync.sync(&mut dm, &mut camera);
        assert!(!cache.refresh(&dm));
    }
}

#[test]
fn save_gate_project() {
    let base = tempfile::tempdir().unwrap();
    let mut s = crate::session::EditorSession::new();
    let mut cache = SceneCache::default();
    let mut key = None;
    for name in ["A", "B"] {
        let root = base.path().join(name);
        let assets = root.join("assets");
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(assets.join("sky.png"), name).unwrap();
        s.save_to(root.join("game.snplace")).unwrap();
        cache.project(s.documents.epoch, s.path.as_deref());
        assert!(cache.refresh(&s.dm.borrow()));
        let actual = cache.scene().sky_settings.assets.as_ref().unwrap();
        assert_eq!(
            std::fs::read_to_string(actual.join("sky.png")).unwrap(),
            name
        );
        assert_ne!(key, Some(cache.view().key));
        key = Some(cache.view().key);
    }
}

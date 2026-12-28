//! One background batch per viewport. The UI keeps the previous generation until completion.
use crate::{
    mesh_part::{project_asset, POLICY},
    skinned::SkinnedAsset,
};
use std::{
    collections::HashMap,
    path::Path,
    sync::{mpsc, Arc},
    time::{Duration, Instant},
};
type Models = HashMap<String, Option<Arc<SkinnedAsset>>>;
#[derive(Default)]
pub(crate) struct Stream {
    models: Models,
    pending: Option<mpsc::Receiver<Models>>,
    checked: Option<Instant>,
    dirty: bool,
}
impl Stream {
    pub fn lookup(&mut self, id: &str) -> Option<Arc<SkinnedAsset>> {
        if let Some(found) = self.models.get(id) {
            return found.clone();
        }
        self.models
            .entry(id.to_owned())
            .or_insert_with(|| {
                self.dirty = true;
                None
            })
            .clone()
    }
    pub fn retain(&mut self, used: &std::collections::HashSet<String>) {
        self.models.retain(|k, _| used.contains(k));
    }
    pub fn poll(&mut self, root: &Path) -> (bool, Option<Duration>) {
        let mut changed = false;
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(results) => {
                    for (id, asset) in results {
                        if let Some(old) = self.models.get_mut(&id) {
                            changed |= old.as_ref().map(|a| a.key) != asset.as_ref().map(|a| a.key);
                            *old = asset;
                        }
                    }
                    self.checked = Some(Instant::now());
                    self.pending = None;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.dirty = true;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if self.models.is_empty() {
            return (changed, None);
        }
        let delay = Duration::from_millis(POLICY.refresh_ms);
        if self.pending.is_none()
            && (self.dirty || self.checked.is_none_or(|t| t.elapsed() >= delay))
        {
            let ids: Vec<_> = self.models.keys().cloned().collect();
            let root = root.to_owned();
            let (tx, rx) = mpsc::channel();
            self.pending = Some(rx);
            self.dirty = false;
            std::thread::spawn(move || {
                let mut results = Models::new();
                for id in ids {
                    let asset = project_asset(&id, Some(&root));
                    results.insert(id, asset);
                }
                let _ = tx.send(results);
            });
        }
        (
            changed,
            Some(if self.pending.is_some() {
                Duration::from_millis(POLICY.poll_ms)
            } else {
                delay.saturating_sub(self.checked.map_or(Duration::ZERO, |t| t.elapsed()))
            }),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn removed_models_do_not_hold_the_worker_open() {
        let mut stream = Stream::default();
        assert!(stream.lookup("missing").is_none());
        stream.retain(&Default::default());
        assert_eq!(stream.poll(Path::new(".")), (false, None));
    }
}

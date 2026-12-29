//! Context-local GUI and decal textures. Local file reads and decoding run off the UI thread.
use egui::{Context, TextureHandle, TextureOptions};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{mpsc, Arc, Mutex, Weak},
    time::{Duration, Instant, SystemTime},
};

type Stamp = (SystemTime, u64);
#[derive(Default)]
struct Entry {
    stamp: Option<Stamp>,
    checked: Option<Instant>,
    pending: bool,
    texture: Option<TextureHandle>,
}

struct Request {
    ctx: Context,
    root: Option<PathBuf>,
    id: String,
    repeat: bool,
    entry: Weak<Mutex<Entry>>,
    now: Instant,
}

impl Request {
    fn run(self) {
        let Some(slot) = self.entry.upgrade() else {
            return;
        };
        let stamp = self
            .root
            .as_deref()
            .and_then(|root| sentez_types::asset_id::project_file(root, &self.id))
            .and_then(|p| p.metadata().ok())
            .and_then(|m| Some((m.modified().ok()?, m.len())));
        {
            let mut entry = slot.lock().unwrap();
            if stamp.is_some() && stamp == entry.stamp && entry.texture.is_some() {
                entry.pending = false;
                entry.checked = Some(self.now);
                return;
            }
        }
        let loaded = crate::decal::load_image(&self.id, self.root.as_deref()).map(|image| {
            let rgba = image.into_rgba8();
            let size = [rgba.width() as usize, rgba.height() as usize];
            let image = egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw());
            let options = if self.repeat {
                TextureOptions::LINEAR_REPEAT
            } else {
                TextureOptions::LINEAR
            };
            self.ctx.load_texture(&self.id, image, options)
        });
        let mut entry = slot.lock().unwrap();
        let changed = loaded.is_some() || entry.texture.is_some();
        *entry = Entry {
            stamp,
            checked: Some(self.now),
            texture: loaded,
            pending: false,
        };
        drop(entry);
        if changed {
            self.ctx.request_repaint();
        }
    }
}

#[derive(Default)]
struct Cache {
    pass: u64,
    slots: HashMap<egui::Id, (u64, Arc<Mutex<Entry>>)>,
    worker: Option<mpsc::SyncSender<Request>>,
}

fn cache(ctx: &Context) -> Arc<Mutex<Cache>> {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Arc<Mutex<Cache>>>(egui::Id::new("image-cache"))
            .clone()
    })
}

fn worker() -> Option<mpsc::SyncSender<Request>> {
    let (tx, rx) = mpsc::sync_channel::<Request>(crate::mesh_part::POLICY.entries.max(1));
    std::thread::Builder::new()
        .spawn(move || {
            for request in rx {
                request.run();
            }
        })
        .ok()?;
    Some(tx)
}

/// Fixed-frame snapshots need completed textures before the final paint.
pub fn synchronous_images(ctx: &Context) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::new("sync-images"), true));
}

pub(crate) fn begin_frame(ctx: &Context) {
    let frame = ctx.cumulative_pass_nr();
    let cache = cache(ctx);
    let mut state = cache.lock().unwrap();
    if state.pass != frame {
        state.pass = frame;
        state
            .slots
            .retain(|_, (last, _)| frame.saturating_sub(*last) <= 1);
    }
}

pub(crate) fn texture(
    ctx: &Context,
    id: &str,
    root: Option<&Path>,
    repeat: bool,
    now: Instant,
) -> Option<TextureHandle> {
    let key = egui::Id::new((root, id, repeat));
    let frame = ctx.cumulative_pass_nr();
    let cache = cache(ctx);
    let slot = {
        let mut state = cache.lock().unwrap();
        let (seen, slot) = state.slots.entry(key).or_default();
        *seen = frame;
        slot.clone()
    };
    let local = id.starts_with(sentez_types::asset_id::project_prefix());
    let old = {
        let mut entry = slot.lock().unwrap();
        let interval = Duration::from_millis(crate::mesh_part::POLICY.refresh_ms);
        if entry.pending
            || entry
                .checked
                .is_some_and(|t| !local || now.saturating_duration_since(t) < interval)
        {
            return entry.texture.clone();
        }
        entry.pending = true;
        entry.texture.clone()
    };
    let request = Request {
        ctx: ctx.clone(),
        root: root.map(Path::to_path_buf),
        id: id.to_owned(),
        repeat,
        entry: Arc::downgrade(&slot),
        now,
    };
    if !local
        || ctx.data(|d| {
            d.get_temp::<bool>(egui::Id::new("sync-images"))
                .unwrap_or_default()
        })
    {
        request.run();
        return slot.lock().unwrap().texture.clone();
    }
    let queued = {
        let mut state = cache.lock().unwrap();
        if state.worker.is_none() {
            state.worker = worker();
        }
        match state.worker.as_ref().map(|tx| tx.try_send(request)) {
            Some(Ok(())) => true,
            Some(Err(mpsc::TrySendError::Full(_))) => false,
            _ => {
                state.worker = None;
                false
            }
        }
    };
    if !queued {
        slot.lock().unwrap().pending = false;
        ctx.request_repaint_after(Duration::from_millis(crate::mesh_part::POLICY.poll_ms));
    }
    old
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pending_images_are_shared_and_unused_entries_expire() {
        let ctx = Context::default();
        let id = format!("{}missing.png", sentez_types::asset_id::project_prefix());
        let now = Instant::now();
        let _ = ctx.run(Default::default(), |ctx| {
            begin_frame(ctx);
            for _ in 0..2 {
                assert!(texture(ctx, &id, None, false, now).is_none());
            }
        });
        let state = cache(&ctx);
        assert_eq!(state.lock().unwrap().slots.len(), 1);
        for _ in 0..2 {
            let _ = ctx.run(Default::default(), begin_frame);
        }
        assert!(state.lock().unwrap().slots.is_empty());
    }
}

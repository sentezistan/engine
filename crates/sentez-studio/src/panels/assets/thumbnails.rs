use super::{files, L};
use egui::{ColorImage, Context, TextureHandle};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, SyncSender};

type Decoded = (String, Option<ColorImage>);

struct Worker {
    requests: SyncSender<String>,
    results: Receiver<Decoded>,
}

fn decode(dir: Option<&std::path::Path>, id: &str) -> Option<ColorImage> {
    let image = sentez_render::shared_image(id, dir)?;
    let (w, h) = image.dimensions();
    let scale = L.max / w.max(h).max(1) as f32;
    let side = |n| ((n as f32 * scale).round() as u32).max(1);
    let thumb = image::imageops::thumbnail(image.as_ref(), side(w), side(h));
    let size = [thumb.width() as usize, thumb.height() as usize];
    Some(ColorImage::from_rgba_unmultiplied(size, &thumb))
}

impl Worker {
    fn start(dir: Option<PathBuf>, ctx: Context) -> std::io::Result<Self> {
        let capacity = L.thumbnail_queue.max(1);
        let (requests, input) = mpsc::sync_channel::<String>(capacity);
        let (output, results) = mpsc::sync_channel(capacity);
        std::thread::Builder::new().spawn(move || {
            for id in input {
                let image = decode(dir.as_deref(), &id);
                if output.send((id, image)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        })?;
        Ok(Self { requests, results })
    }
}

#[derive(Default)]
pub(super) struct Thumbnails {
    worker: Option<Worker>,
    recent: std::collections::VecDeque<String>,
    cache: HashMap<String, Option<TextureHandle>>,
}

impl Thumbnails {
    pub(super) fn poll(&mut self, ctx: &Context) {
        let Some(worker) = &self.worker else { return };
        for (id, image) in worker.results.try_iter().take(L.thumbnail_queue.max(1)) {
            let texture = image.map(|img| ctx.load_texture(&id, img, Default::default()));
            if let Some(tile) = self.cache.get_mut(&id) {
                *tile = texture;
            }
        }
    }

    pub(super) fn get(
        &mut self,
        ctx: &Context,
        session: &crate::session::EditorSession,
        id: &str,
    ) -> Option<&TextureHandle> {
        if let Some(i) = self.recent.iter().position(|k| k == id) {
            self.recent.remove(i);
        }
        self.recent.push_back(id.to_owned());
        while self.recent.len() > L.thumbnail_cache.max(1) {
            if let Some(key) = self.recent.pop_front() {
                self.cache.remove(&key);
            }
        }
        if !self.cache.contains_key(id) {
            // Headless capture advances a fixed number of frames without a live event loop.
            if crate::snapshot::asset_snapshot(ctx) {
                let texture = decode(files::root(session).as_deref(), id)
                    .map(|img| ctx.load_texture(id, img, Default::default()));
                return self.cache.entry(id.to_owned()).or_insert(texture).as_ref();
            }
            if self.worker.is_none() {
                match Worker::start(files::root(session), ctx.clone()) {
                    Ok(worker) => self.worker = Some(worker),
                    Err(error) => {
                        session.error(error.to_string());
                        self.cache.insert(id.to_owned(), None);
                        return None;
                    }
                }
            }
            // A full queue leaves the tile eligible for the next visible frame.
            let worker = self.worker.as_ref()?;
            if worker.requests.try_send(id.to_owned()).is_ok() {
                self.cache.insert(id.to_owned(), None);
            }
        }
        self.cache.get(id)?.as_ref()
    }
}

#[test]
fn worker_returns_a_bounded_preview_and_survives_missing_assets() {
    let worker = Worker::start(None, Context::default()).unwrap();
    let moon = sentez_render::BUILTINS
        .iter()
        .find(|a| a.1 == "moon.png")
        .unwrap();
    for id in ["project://missing.png", moon.0] {
        worker.requests.send(id.to_owned()).unwrap();
        let (actual, image) = worker.results.recv().unwrap();
        assert_eq!(actual, id);
        if id == moon.0 {
            assert!(image
                .unwrap()
                .size
                .iter()
                .all(|&n| n > 0 && n <= L.max as usize));
        } else {
            assert!(image.is_none());
        }
    }
}

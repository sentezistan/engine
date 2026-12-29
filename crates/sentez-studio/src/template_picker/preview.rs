use super::folder;
use crate::config;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use sentez_dom::DataModel;
use sentez_project::templates::Template;
use sentez_render::depth::{render, Quality};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, TryRecvError};

fn scene_image(dm: &DataModel) -> ColorImage {
    let camera = sentez_runtime::play::camera::game_camera(dm).unwrap_or_default();
    let style = config::home();
    let scene = sentez_render::extract(dm);
    let image = render(
        &scene,
        &camera,
        style.preview_width,
        style.preview_height,
        Quality::full(),
    );
    ColorImage::from_rgba_unmultiplied([image.width, image.height], &image.rgba)
}

fn project_image(path: &Path) -> Option<ColorImage> {
    let file = folder::resolve(path).ok()?;
    let (dm, _) = sentez_project::place::load(sentez_reflection::embedded(), &file).ok()?;
    Some(scene_image(&dm))
}

#[derive(Default)]
pub(super) struct Previews {
    templates: HashMap<String, Option<TextureHandle>>,
    projects: HashMap<PathBuf, Option<TextureHandle>>,
    pending: Option<(PathBuf, Receiver<Option<ColorImage>>)>,
}

impl Previews {
    pub fn refresh_projects(&mut self) {
        self.projects.clear();
    }

    #[cfg(test)]
    pub(super) fn ready_project(&mut self, path: PathBuf) {
        let (tx, rx) = mpsc::channel();
        tx.send(project_image(&path)).unwrap();
        self.pending = Some((path, rx));
    }

    pub fn template(&mut self, ctx: &Context, template: &Template) -> Option<TextureHandle> {
        self.templates
            .entry(template.name.clone())
            .or_insert_with(|| {
                let image = image::load_from_memory(template.thumbnail)
                    .ok()?
                    .into_rgba8();
                let size = [image.width() as usize, image.height() as usize];
                let pixels = ColorImage::from_rgba_unmultiplied(size, &image);
                Some(ctx.load_texture(&template.name, pixels, TextureOptions::LINEAR))
            })
            .clone()
    }

    pub fn poll(&mut self, ctx: &Context) {
        let Some((path, rx)) = self.pending.take() else {
            return;
        };
        match rx.try_recv() {
            Err(TryRecvError::Empty) => self.pending = Some((path, rx)),
            result => {
                let texture = result.ok().flatten().map(|image| {
                    ctx.load_texture(path.display().to_string(), image, TextureOptions::LINEAR)
                });
                self.projects.insert(path, texture);
            }
        }
    }

    // Only one saved scene is loaded at a time. Never construct a VM for a thumbnail.
    pub fn project(&mut self, ctx: &Context, path: &Path) -> (Option<TextureHandle>, bool) {
        if let Some(tex) = self.projects.get(path) {
            return (tex.clone(), false);
        }
        if self.pending.is_none() {
            let (tx, rx) = mpsc::channel();
            let source = path.to_owned();
            let wake = ctx.clone();
            self.pending = Some((source.clone(), rx));
            std::thread::spawn(move || {
                let image = std::panic::catch_unwind(|| project_image(&source))
                    .ok()
                    .flatten();
                let _ = tx.send(image);
                wake.request_repaint();
            });
        }
        (None, true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn project_thumbnail_matches_the_saved_scene_and_camera() {
        let dir = tempfile::tempdir().unwrap();
        let template = &sentez_project::templates::builtin()[0];
        let dm = sentez_project::templates::instantiate(sentez_reflection::embedded(), template)
            .unwrap();
        let path = folder::create(dir.path(), "Preview", &dm, None).unwrap();
        let expected = scene_image(&dm);
        let actual = project_image(&path).unwrap();
        assert_eq!(actual.size, expected.size);
        assert_eq!(actual.pixels, expected.pixels);
        assert!(project_image(&dir.path().join("missing")).is_none());
    }
}

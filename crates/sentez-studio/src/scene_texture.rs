//! Shows the depth-buffered reference render in the viewport. While the camera is
//! changing it draws a cheap draft, then refines to full quality on the next idle frame.

use crate::scene_update::SceneView;
use egui::{Color32, ColorImage, Painter, Rect, TextureHandle, TextureOptions};
use sentez_render::depth::{render, Quality};
use sentez_render::{style, Camera, DrawPart, Scene};
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

#[derive(Default)]
pub struct SceneTexture {
    handle: Option<TextureHandle>,
    motion: crate::gpu_viewport::Motion,
    drawn_key: Option<(u64, u64, bool)>,
}

pub(crate) fn part_hash(p: &DrawPart) -> u64 {
    let mut h = DefaultHasher::new();
    p.id.0.hash(&mut h);
    let c = &p.cframe;
    for v in [c.position.x, c.position.y, c.position.z]
        .into_iter()
        .chain(c.rotation.to_cols_array())
        .chain([
            p.size.x, p.size.y, p.size.z, p.color.r, p.color.g, p.color.b,
        ])
        .chain([p.transparency, p.reflectance])
    {
        v.to_bits().hash(&mut h);
    }
    (p.shape as u8).hash(&mut h);
    p.material.hash(&mut h);
    p.cast_shadow.hash(&mut h);
    h.finish()
}

#[cfg(test)]
pub(crate) fn scene_key(scene: &Scene) -> u64 {
    scene_key_with(scene, part_hash)
}

pub(crate) fn scene_key_with(scene: &Scene, mut part: impl FnMut(&DrawPart) -> u64) -> u64 {
    let mut h = DefaultHasher::new();
    for d in &scene.skinned {
        d.id.0.hash(&mut h);
        d.asset.key.hash(&mut h);
        d.cast_shadow.hash(&mut h);
        d.double_sided.hash(&mut h);
        d.tint.to_array().map(f32::to_bits).hash(&mut h);
        d.color_map.hash(&mut h);
        d.pbr_maps.hash(&mut h);
        d.opacity.to_bits().hash(&mut h);
        for m in d.palette.iter() {
            m.to_cols_array().map(f32::to_bits).hash(&mut h);
        }
    }
    for p in scene.cpu_parts() {
        part(p).hash(&mut h);
    }
    for s in &scene.surfaces {
        (s.id.0, &s.image, s.zindex, s.late).hash(&mut h);
        for v in s.corners.iter().flat_map(|c| c.to_array()) {
            v.to_bits().hash(&mut h);
        }
        for v in s.uv.iter().flat_map(|c| c.to_array()) {
            v.to_bits().hash(&mut h);
        }
        s.host_color
            .map(|c| [c.r, c.g, c.b].map(f32::to_bits))
            .hash(&mut h);
        [s.color.r, s.color.g, s.color.b, s.alpha]
            .map(f32::to_bits)
            .hash(&mut h);
    }
    scene.global_shadows.hash(&mut h);
    scene.light_dir.to_array().map(f32::to_bits).hash(&mut h);
    scene.sky_settings.images.hash(&mut h);
    scene.sky_settings.assets.hash(&mut h);
    scene.sky_settings.celestial.map(f32::to_bits).hash(&mut h);
    scene
        .sky
        .map(|v| [v.x, v.y, v.z].map(f32::to_bits))
        .hash(&mut h);
    scene.daylight.to_bits().hash(&mut h);
    scene.environment.diffuse.to_bits().hash(&mut h);
    scene.environment.specular.to_bits().hash(&mut h);
    scene.environment.exposure_ev.to_bits().hash(&mut h);
    scene.environment.sunlight.to_bits().hash(&mut h);
    scene
        .environment
        .bloom
        .map(|b| [b.intensity, b.size, b.threshold].map(f32::to_bits))
        .hash(&mut h);
    scene
        .environment
        .focus
        .map(|v| [v.distance, v.radius, v.near, v.far].map(f32::to_bits))
        .hash(&mut h);
    h.finish()
}

pub(crate) fn view_key(camera: &Camera, size: [usize; 2]) -> u64 {
    let mut h = DefaultHasher::new();
    size.hash(&mut h);
    for v in [
        camera.fov_degrees,
        camera.eye.x,
        camera.eye.y,
        camera.eye.z,
        camera.yaw,
        camera.pitch,
    ] {
        v.to_bits().hash(&mut h);
    }
    h.finish()
}

impl SceneTexture {
    pub fn paint(&mut self, painter: &Painter, rect: Rect, scene: &SceneView, camera: &Camera) {
        let ctx = painter.ctx();
        let draft_scale = style().render.draft_scale;
        let pixels = |scale: f32| {
            let ppp = ctx.pixels_per_point();
            [
                ((rect.width() * ppp * scale).round() as usize).max(1),
                ((rect.height() * ppp * scale).round() as usize).max(1),
            ]
        };
        let scene_now = scene.key;
        let changing = self.motion.update(camera, ctx);
        let (size, quality) = if changing {
            (pixels(draft_scale), Quality::draft())
        } else {
            (pixels(1.0), Quality::full())
        };
        let key = (scene_now, view_key(camera, size), changing);
        if self.drawn_key != Some(key) || self.handle.is_none() {
            let image = render(scene.scene, camera, size[0], size[1], quality);
            let color =
                ColorImage::from_rgba_unmultiplied([image.width, image.height], &image.rgba);
            match &mut self.handle {
                Some(handle) => handle.set(color, TextureOptions::LINEAR),
                None => {
                    self.handle =
                        Some(ctx.load_texture("viewport-scene", color, TextureOptions::LINEAR))
                }
            }
            self.drawn_key = Some(key);
        }

        if let Some(handle) = &self.handle {
            let uv = Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            crate::ui::retain_texture(painter.ctx(), handle);
            painter.image(handle.id(), rect, uv, Color32::WHITE);
        }
    }
}

#[cfg(test)]
mod key_tests {
    use super::scene_key;
    use sentez_types::{names as n, CFrame, Variant};

    #[test]
    fn key_follows_character_pose_and_opacity() {
        let mut dm = sentez_dom::DataModel::new(sentez_reflection::embedded());
        let (model, _) = sentez_dom::character::mannequin(&mut dm, CFrame::IDENTITY).unwrap();
        let ws = dm.get_service(n::Workspace).unwrap();
        dm.set_parent(model, Some(ws)).unwrap();
        let mesh = dm
            .find_first_child(model, &sentez_dom::character::CONFIG.visual_name, false)
            .unwrap();
        let before = scene_key(&sentez_render::extract(&dm));
        assert_eq!(before, scene_key(&sentez_render::extract(&dm)));
        let bone = dm
            .descendants(mesh)
            .into_iter()
            .find(|b| dm.is_a(*b, n::Bone))
            .unwrap();
        let pose = CFrame::from_position(sentez_types::Vector3::new(0.0, 1.0, 0.0));
        dm.set_property(bone, n::Transform, Variant::CFrame(pose))
            .unwrap();
        let posed = scene_key(&sentez_render::extract(&dm));
        assert_ne!(before, posed);
        dm.set_property(mesh, n::Transparency, Variant::Float(0.5))
            .unwrap();
        let mut scene = sentez_render::extract(&dm);
        assert_ne!(posed, scene_key(&scene));
        let before = scene_key(&scene);
        scene.skinned[0].cast_shadow = !scene.skinned[0].cast_shadow;
        let shadow = scene_key(&scene);
        assert_ne!(before, shadow);
        scene.skinned[0].double_sided = !scene.skinned[0].double_sided;
        assert_ne!(shadow, scene_key(&scene));
    }
}

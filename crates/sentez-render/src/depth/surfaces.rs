//! Depth-tested, alpha-blended `Decal` / `Texture` quads over the finished geometry.

use super::clip::{clip_near, Vtx};
use super::shadow::ShadowMap;
use super::{color, shade, Target};
use crate::camera::Camera;
use crate::scene::Scene;
use crate::style::style;
use crate::surface::{load_image, TRIANGLES};
use image::RgbaImage;
use sentez_types::glam::{Vec2, Vec3, Vec4};
use std::collections::HashMap;

/// Bilinear, repeating sample in 0..1 per channel.
fn sample(image: &RgbaImage, uv: Vec2) -> Vec4 {
    let size = Vec2::new(image.width() as f32, image.height() as f32);
    let p = uv * size - Vec2::ONE / 2.0;
    let base = p.floor();
    let f = p - base;
    let texel = |dx: f32, dy: f32| {
        let x = (base.x + dx).rem_euclid(size.x) as u32;
        let y = (base.y + dy).rem_euclid(size.y) as u32;
        let c = image.get_pixel(x.min(image.width() - 1), y.min(image.height() - 1));
        Vec4::from_array(c.0.map(f32::from)) / f32::from(u8::MAX)
    };
    texel(0.0, 0.0)
        .lerp(texel(1.0, 0.0), f.x)
        .lerp(texel(0.0, 1.0).lerp(texel(1.0, 1.0), f.x), f.y)
}

pub(super) fn draw(t: &mut Target, camera: &Camera, scene: &Scene, shadow: Option<&ShadowMap>) {
    let mut images: HashMap<&str, Option<RgbaImage>> = HashMap::new();
    let view = camera.view();
    let size = Vec2::new(t.w as f32, t.h as f32);
    let to_sun = -scene.light_dir.normalize();
    for surface in &scene.surfaces {
        let assets = scene.sky_settings.assets.as_deref();
        let Some(image) = images
            .entry(surface.image.as_str())
            .or_insert_with(|| load_image(&surface.image, assets).map(|i| i.into_rgba8()))
        else {
            continue;
        };
        let tint = Vec3::new(surface.color.r, surface.color.g, surface.color.b);
        for tri in TRIANGLES {
            let poly = tri.map(|i| Vtx {
                view: view.transform_point3(surface.corners[i]),
                world: surface.corners[i],
                normal: surface.normal,
                uv: surface.uv[i],
            });
            let poly = clip_near(&poly, style().camera.near);
            for i in 1..poly.len().saturating_sub(1) {
                let v = [poly[0], poly[i], poly[i + 1]];
                let s = v.map(|v| camera.to_screen(v.view, size));
                let inv_z = v.map(|v| 1.0 / -v.view.z);
                let edge = |a: Vec2, b: Vec2, p: Vec2| (b - a).perp_dot(p - a);
                let area = edge(s[0], s[1], s[2]);
                if area == 0.0 {
                    continue;
                }
                let low = s[0].min(s[1]).min(s[2]).floor().max(Vec2::ZERO);
                let high = s[0].max(s[1]).max(s[2]).ceil().min(size).max(Vec2::ZERO);
                for y in low.y as usize..high.y as usize {
                    for x in low.x as usize..high.x as usize {
                        let p = Vec2::new(x as f32, y as f32) + Vec2::ONE / 2.0;
                        let b = [
                            edge(s[1], s[2], p) / area,
                            edge(s[2], s[0], p) / area,
                            edge(s[0], s[1], p) / area,
                        ];
                        if b.iter().any(|w| *w < 0.0) {
                            continue;
                        }
                        let depth = b[0] * inv_z[0] + b[1] * inv_z[1] + b[2] * inv_z[2];
                        let slot = y * t.w + x;
                        if depth <= t.inv_depth[slot] {
                            continue;
                        }
                        let w = [
                            b[0] * inv_z[0] / depth,
                            b[1] * inv_z[1] / depth,
                            b[2] * inv_z[2] / depth,
                        ];
                        let world = v[0].world * w[0] + v[1].world * w[1] + v[2].world * w[2];
                        let uv = v[0].uv * w[0] + v[1].uv * w[1] + v[2].uv * w[2];
                        let texel = sample(image, uv);
                        let mut alpha = texel.w * surface.alpha;
                        if alpha <= 0.0 {
                            continue;
                        }
                        let visibility =
                            shadow.map_or(1.0, |m| m.visibility(world, surface.normal));
                        let albedo = color::srgb_to_linear(texel.truncate() * tint);
                        if let Some(host) = surface.host_color {
                            let host = Vec3::new(host.r, host.g, host.b);
                            alpha = color::linear_alpha(
                                color::srgb_to_linear(host).max_element(),
                                albedo.max_element(),
                                alpha,
                            );
                        }
                        let lit = shade::shade(
                            albedo,
                            surface.normal,
                            (camera.eye - world).normalize_or_zero(),
                            to_sun,
                            scene.daylight,
                            visibility,
                        );
                        t.color[slot] = t.color[slot].lerp(lit, alpha);
                    }
                }
            }
        }
    }
}

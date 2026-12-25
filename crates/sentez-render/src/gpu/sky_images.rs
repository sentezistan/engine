use crate::sky::Settings;
use wgpu::*;
const SIDE: u32 = 512;
pub struct Images {
    texture: Texture,
    pub view: TextureView,
    last: Option<Settings>,
}
impl Images {
    pub fn new(device: &Device) -> Self {
        let texture = device.create_texture(&TextureDescriptor {
            label: Some("sky images"),
            size: Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 8,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: TextureDimension::D2,
            format: TextureFormat::Rgba8UnormSrgb,
            usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        Self {
            texture,
            view,
            last: None,
        }
    }
    pub fn sync(&mut self, queue: &Queue, s: &Settings) {
        if self
            .last
            .as_ref()
            .is_some_and(|l| l.images == s.images && l.assets == s.assets)
        {
            return;
        }
        for (i, id) in s.images.iter().enumerate() {
            let bytes = load(s, id).unwrap_or_else(|| {
                let pixel = match id.as_str() {
                    "builtin://sky/clear" => [0, 0, 0, 1],
                    "builtin://sky/clouds" | "" if i < 6 => [0, 0, 0, 0],
                    "builtin://sky/sun" => [255, 242, 211, 255],
                    "builtin://sky/moon" => [210, 222, 255, 255],
                    _ => [0, 0, 0, 1],
                };
                pixel.repeat((SIDE * SIDE) as usize)
            });
            queue.write_texture(
                ImageCopyTexture {
                    texture: &self.texture,
                    mip_level: 0,
                    origin: Origin3d {
                        x: 0,
                        y: 0,
                        z: i as u32,
                    },
                    aspect: TextureAspect::All,
                },
                &bytes,
                ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(4 * SIDE),
                    rows_per_image: Some(SIDE),
                },
                Extent3d {
                    width: SIDE,
                    height: SIDE,
                    depth_or_array_layers: 1,
                },
            );
        }
        self.last = Some(s.clone());
    }
}
fn load(s: &Settings, id: &str) -> Option<Vec<u8>> {
    let text = sentez_types::text::get;
    let builtin = id.starts_with(text("render_sky_images.builtin_materials"));
    if !builtin && !id.starts_with(text("render_sky_images.project")) {
        return None;
    }
    Some(
        crate::surface::load_image(id, s.assets.as_deref())?
            .resize_exact(SIDE, SIDE, image::imageops::FilterType::Triangle)
            .into_rgba8()
            .into_raw(),
    )
}

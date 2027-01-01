use crate::sky::Settings;
use wgpu::*;
const SIDE: u32 = 512;
const CHANNELS: usize = 4;
pub struct Images {
    versions: super::image_versions::Versions,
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
            mip_level_count: SIDE.ilog2() + 1,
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
            versions: Default::default(),
        }
    }
    pub fn sync(&mut self, queue: &Queue, s: &Settings) {
        let mut changed = false;
        self.versions
            .refresh(s.assets.as_deref(), |_| changed = true);
        if !changed
            && self
                .last
                .as_ref()
                .is_some_and(|l| l.images == s.images && l.assets == s.assets)
        {
            return;
        }
        self.versions = Default::default();
        for (i, id) in s.images.iter().enumerate() {
            let loaded = load(&mut self.versions, s, id);
            let uniform = loaded.is_none();
            let mut bytes = loaded.unwrap_or_else(|| {
                let pixel = match id.as_str() {
                    "builtin://sky/clear" => [0, 0, 0, 1],
                    "builtin://sky/clouds" | "" if i < 6 => [0, 0, 0, 0],
                    "builtin://sky/sun" => [255, 242, 211, 255],
                    "builtin://sky/moon" => [210, 222, 255, 255],
                    _ => [0, 0, 0, 1],
                };
                pixel.repeat((SIDE * SIDE) as usize)
            });
            for mip in 0..self.texture.mip_level_count() {
                let side = SIDE >> mip;
                if mip > 0 && !uniform {
                    bytes = super::texture_codec::downsample_kind(&bytes, side * 2, CHANNELS, true);
                }
                queue.write_texture(
                    ImageCopyTexture {
                        texture: &self.texture,
                        mip_level: mip,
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
                        bytes_per_row: Some(CHANNELS as u32 * side),
                        rows_per_image: Some(side),
                    },
                    Extent3d {
                        width: side,
                        height: side,
                        depth_or_array_layers: 1,
                    },
                );
            }
        }
        self.last = Some(s.clone());
    }
}
fn load(versions: &mut super::image_versions::Versions, s: &Settings, id: &str) -> Option<Vec<u8>> {
    let text = sentez_types::text::get;
    let builtin = id.starts_with(text("render_sky_images.builtin_materials"));
    if !builtin && !id.starts_with(text("render_sky_images.project")) {
        return None;
    }
    let image = versions.load(s.assets.as_deref(), id)?;
    let filter = image::imageops::FilterType::Triangle;
    Some(image::imageops::resize(image.as_ref(), SIDE, SIDE, filter).into_raw())
}

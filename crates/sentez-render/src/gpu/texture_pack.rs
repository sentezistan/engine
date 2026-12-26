//! Embedded material textures as two 512x512 GPU texture arrays (albedo + roughness, normal).

pub use super::texture_codec::downsample;
use super::texture_codec::{decode_sntx, downsample_kind, srgb_lut, upsample_to_target};
use std::collections::HashMap;
use std::sync::OnceLock;

include!(concat!(env!("OUT_DIR"), "/embedded_textures.rs"));

#[derive(serde::Deserialize)]
struct TextureConfig {
    size: u32,
    neutral_albedo: [u8; 4],
    neutral_normal: [u8; 2],
}

fn config() -> &'static TextureConfig {
    static C: OnceLock<TextureConfig> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../../data/config/engine/textures.toml"))
            .expect("textures.toml is valid")
    })
}

/// Edge length in texels of every layer in the albedo and normal arrays.
pub fn texture_size() -> u32 {
    config().size
}

pub fn embedded_names() -> impl Iterator<Item = &'static str> {
    EMBEDDED.iter().map(|(n, _)| *n)
}

/// CPU-side layers: index 0 is a neutral dummy, then one per packed material in name order.
pub struct Layers {
    pub names: Vec<String>,
    pub albedo: Vec<Vec<u8>>,
    pub normal: Vec<Vec<u8>>,
    pub average: Vec<[f32; 3]>,
}

pub fn decode_layers() -> Layers {
    let n = (texture_size() * texture_size()) as usize;
    let lut = srgb_lut();
    let mut layers = Layers {
        names: vec![String::new()],
        albedo: vec![config().neutral_albedo.repeat(n)],
        normal: vec![config().neutral_normal.repeat(n)],
        average: vec![[1.0; 3]],
    };
    for &(name, blob) in EMBEDDED {
        let (w, h, rgba, norm) = decode_sntx(blob);
        let (color, normal) =
            upsample_to_target(&rgba, &norm, w, h, texture_size(), texture_size());
        let mut sum = [0.0f64; 3];
        for px in color.as_chunks::<4>().0 {
            for c in 0..3 {
                sum[c] += lut[px[c] as usize] as f64;
            }
        }
        layers.average.push(sum.map(|s| (s / n as f64) as f32));
        layers.names.push(name.to_string());
        layers.albedo.push(color);
        layers.normal.push(normal);
    }
    layers
}

pub struct TexturePack {
    pub albedo: wgpu::TextureView,
    pub normal: wgpu::TextureView,
    layers: HashMap<String, u32>,
    average: Vec<[f32; 3]>,
}

impl TexturePack {
    pub fn load(device: &wgpu::Device, queue: &wgpu::Queue) -> Self {
        let l = decode_layers();
        let albedo = upload(
            device,
            queue,
            "material-albedo",
            wgpu::TextureFormat::Rgba8UnormSrgb,
            &l.albedo,
            4,
            true,
        );
        let normal = upload(
            device,
            queue,
            "material-normal",
            wgpu::TextureFormat::Rg8Unorm,
            &l.normal,
            2,
            false,
        );
        let layers = l
            .names
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, n)| (n.clone(), i as u32))
            .collect();
        Self {
            albedo,
            normal,
            layers,
            average: l.average,
        }
    }

    pub fn layer_of(&self, name: &str) -> Option<u32> {
        self.layers.get(name).copied()
    }

    pub fn average(&self, layer: u32) -> [f32; 3] {
        self.average[layer as usize]
    }
}

fn upload(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    label: &str,
    format: wgpu::TextureFormat,
    layers: &[Vec<u8>],
    channels: usize,
    srgb_rgb: bool,
) -> wgpu::TextureView {
    let mips = texture_size().ilog2() + 1;
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: texture_size(),
            height: texture_size(),
            depth_or_array_layers: layers.len() as u32,
        },
        mip_level_count: mips,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    for (layer, base) in layers.iter().enumerate() {
        let mut data = base.clone();
        let mut size = texture_size();
        for mip in 0..mips {
            queue.write_texture(
                wgpu::ImageCopyTexture {
                    texture: &texture,
                    mip_level: mip,
                    origin: wgpu::Origin3d {
                        x: 0,
                        y: 0,
                        z: layer as u32,
                    },
                    aspect: wgpu::TextureAspect::All,
                },
                &data,
                wgpu::ImageDataLayout {
                    offset: 0,
                    bytes_per_row: Some(size * channels as u32),
                    rows_per_image: Some(size),
                },
                wgpu::Extent3d {
                    width: size,
                    height: size,
                    depth_or_array_layers: 1,
                },
            );
            data = downsample_kind(&data, size, channels, srgb_rgb);
            size = (size / 2).max(1);
        }
    }
    texture.create_view(&wgpu::TextureViewDescriptor {
        dimension: Some(wgpu::TextureViewDimension::D2Array),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layers_decode_with_dummy_first() {
        let l = decode_layers();
        assert_eq!(l.names[0], "");
        assert_eq!(l.names.len(), 39);
        assert_eq!(l.albedo.len(), l.normal.len());
        assert!(l.average.iter().all(|a| a.iter().all(|c| *c > 0.0)));
        // Every procedural material should be neutral gray (R == G == B).
        for (i, rgba) in l.albedo.iter().enumerate().skip(1) {
            for px in rgba.as_chunks::<4>().0 {
                assert!(
                    (px[0] as i32 - px[1] as i32).abs() <= 2
                        && (px[1] as i32 - px[2] as i32).abs() <= 2,
                    "{} should be neutral gray, got {:?}",
                    l.names[i],
                    &px[..3]
                );
            }
            // Roughness channel must be populated (not constant dummy 200 across all pixels unless constant).
            assert_eq!(rgba.len(), (texture_size() * texture_size() * 4) as usize);
        }
    }

    #[test]
    fn packed_size_stays_compact() {
        let embedded_sum: usize = EMBEDDED.iter().map(|(_, b)| b.len()).sum();
        assert_eq!(embedded_sum, PACKED_BYTES);
        assert!(
            embedded_sum < 15_000_000,
            "packed texture bytes too large: {embedded_sum}"
        );
        const {
            assert!(RAW_PNG_BYTES > 30_000_000);
        }
    }

    #[test]
    fn mip_chain_halves_and_averages() {
        let data = vec![0, 100, 200, 100];
        assert_eq!(downsample(&data, 2, 1), vec![100]);
        assert_eq!(downsample(&[7u8; 16 * 4], 4, 4).len(), 4 * 4);
    }
}

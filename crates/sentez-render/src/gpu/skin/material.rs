//! Linear material channels, separate from sRGB albedo and shared mesh geometry.
use crate::skinned::{MeshMaps, PbrOverrides, SkinnedAsset};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use wgpu::{util::DeviceExt, *};

pub(in crate::gpu) fn layout(device: &Device) -> BindGroupLayout {
    let channel = |binding| BindGroupLayoutEntry {
        binding,
        visibility: ShaderStages::FRAGMENT,
        ty: BindingType::Texture {
            sample_type: TextureSampleType::Float { filterable: true },
            view_dimension: TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    };
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: None,
        entries: &[
            channel(0),
            channel(1),
            channel(2),
            channel(3),
            BindGroupLayoutEntry {
                binding: 4,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Buffer {
                    ty: BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            },
        ],
    })
}

type Pair = (Option<usize>, Option<usize>);

#[derive(Default)]
struct Variant {
    active: bool,
    bindings: HashMap<Pair, BindGroup>,
}

#[derive(Default)]
pub(super) struct Cache {
    versions: crate::gpu::image_versions::Versions,
    root: Option<PathBuf>,
    embedded: HashMap<Option<usize>, TextureView>,
    external: HashMap<String, (bool, Option<TextureView>)>,
    variants: HashMap<PbrOverrides, Variant>,
}

fn upload(device: &Device, queue: &Queue, image: &image::RgbaImage) -> TextureView {
    super::super::surface::upload_format(device, queue, image, TextureFormat::Rgba8Unorm)
}

impl Cache {
    pub(super) fn begin(&mut self, root: Option<&Path>) {
        if self.root.as_deref() != root {
            self.external.clear();
            self.variants.clear();
            self.versions = Default::default();
            self.root = root.map(Path::to_path_buf);
        }
        self.versions.refresh(root, |id| {
            self.external.remove(id);
            self.variants.clear();
        });
    }

    pub(super) fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        layout: &BindGroupLayout,
        asset: &SkinnedAsset,
        maps: &PbrOverrides,
    ) {
        let variant = match self.variants.get_mut(maps) {
            Some(variant) => variant,
            None => self.variants.entry(maps.clone()).or_default(),
        };
        if variant.active {
            return;
        }
        variant.active = true;
        for id in [&maps.normal, &maps.roughness, &maps.metalness]
            .into_iter()
            .flatten()
        {
            if let Some((used, _)) = self.external.get_mut(id) {
                *used = true;
            } else {
                let view = self.versions.load(self.root.as_deref(), id)
                    .map(|image| upload(device, queue, &image));
                self.external.insert(id.clone(), (true, view));
            }
        }
        if !variant.bindings.is_empty() {
            return;
        }
        let external = |id: &Option<String>| id.as_ref().and_then(|s| self.external[s].1.as_ref());
        let normal = external(&maps.normal);
        let rough = external(&maps.roughness);
        let metal = external(&maps.metalness);
        for (_, key) in &asset.surfaces {
            let pair = (key.normal, key.metallic_roughness);
            if variant.bindings.contains_key(&pair) {
                continue;
            }
            for index in [None, pair.0, pair.1] {
                self.embedded.entry(index).or_insert_with(|| match index {
                    Some(i) => upload(device, queue, &asset.images[&i]),
                    None => upload(
                        device,
                        queue,
                        &image::RgbaImage::from_pixel(1, 1, image::Rgba(u32::MAX.to_le_bytes())),
                    ),
                });
            }
            let flags = [
                u32::from(normal.is_some() || pair.0.is_some()),
                u32::from(rough.is_some()),
                u32::from(metal.is_some()),
                0,
            ];
            let buffer = device.create_buffer_init(&util::BufferInitDescriptor {
                label: None,
                contents: bytemuck::cast_slice(&flags),
                usage: BufferUsages::UNIFORM,
            });
            let channel = |binding, view| BindGroupEntry {
                binding,
                resource: BindingResource::TextureView(view),
            };
            let fallback = &self.embedded[&None];
            let binding = device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout,
                entries: &[
                    channel(0, normal.unwrap_or(&self.embedded[&pair.0])),
                    channel(1, &self.embedded[&pair.1]),
                    channel(2, rough.unwrap_or(fallback)),
                    channel(3, metal.unwrap_or(fallback)),
                    BindGroupEntry {
                        binding: 4,
                        resource: buffer.as_entire_binding(),
                    },
                ],
            });
            variant.bindings.insert(pair, binding);
        }
    }

    pub(super) fn finish(&mut self) {
        self.variants.retain(|_, v| std::mem::take(&mut v.active));
        self.external.retain(|id, (used, _)| {
            if !*used {
                self.versions.forget(id);
            }
            std::mem::take(used)
        });
    }

    pub(super) fn binding(&self, maps: &PbrOverrides, key: MeshMaps) -> &BindGroup {
        &self.variants[maps].bindings[&(key.normal, key.metallic_roughness)]
    }
}

//! GPU side of `Decal` / `Texture`: cached images with mip chains and one blended draw per quad.

use super::image_versions::Versions;
use super::instances::srgb_to_linear;
use super::pipelines::{DEPTH_FORMAT, HDR_FORMAT};
use crate::decal::TRIANGLES;
use crate::scene::Scene;
use crate::style::style;
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::ops::Range;
use std::path::PathBuf;
use wgpu::*;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
#[allow(dead_code)] // Read by the GPU through `bytemuck`.
struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    /// Texture coordinate and the host's linear intensity, negative without a visible host.
    uv_host: [f32; 3],
    color: [f32; 4],
}

const ATTRS: [VertexAttribute; 4] = vertex_attr_array![
    0 => Float32x3, 1 => Float32x3, 2 => Float32x3, 3 => Float32x4
];

pub fn layout(device: &Device) -> BindGroupLayout {
    device.create_bind_group_layout(&BindGroupLayoutDescriptor {
        label: Some("surface-bgl"),
        entries: &[
            BindGroupLayoutEntry {
                binding: 0,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Texture {
                    sample_type: TextureSampleType::Float { filterable: true },
                    view_dimension: TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            },
            BindGroupLayoutEntry {
                binding: 1,
                visibility: ShaderStages::FRAGMENT,
                ty: BindingType::Sampler(SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

pub fn pipeline(
    device: &Device,
    scene: &BindGroupLayout,
    surface: &BindGroupLayout,
    samples: u32,
) -> RenderPipeline {
    let cfg = &style().surface;
    let module = device.create_shader_module(ShaderModuleDescriptor {
        label: Some("surface"),
        source: ShaderSource::Wgsl(super::shaders::surface_source().into()),
    });
    let layout = device.create_pipeline_layout(&PipelineLayoutDescriptor {
        label: Some("surface-pl"),
        bind_group_layouts: &[scene, surface],
        push_constant_ranges: &[],
    });
    let premultiplied = BlendComponent {
        src_factor: BlendFactor::One,
        dst_factor: BlendFactor::OneMinusSrcAlpha,
        operation: BlendOperation::Add,
    };
    device.create_render_pipeline(&RenderPipelineDescriptor {
        label: Some("surface"),
        layout: Some(&layout),
        vertex: VertexState {
            module: &module,
            entry_point: "vs_surface",
            compilation_options: Default::default(),
            buffers: &[VertexBufferLayout {
                array_stride: std::mem::size_of::<Vertex>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &ATTRS,
            }],
        },
        fragment: Some(FragmentState {
            module: &module,
            entry_point: "fs_surface",
            compilation_options: Default::default(),
            targets: &[Some(ColorTargetState {
                format: HDR_FORMAT,
                blend: Some(BlendState {
                    color: premultiplied,
                    alpha: premultiplied,
                }),
                write_mask: ColorWrites::ALL,
            })],
        }),
        primitive: PrimitiveState::default(),
        depth_stencil: Some(DepthStencilState {
            format: DEPTH_FORMAT,
            depth_write_enabled: false,
            depth_compare: CompareFunction::GreaterEqual,
            stencil: StencilState::default(),
            bias: DepthBiasState {
                constant: cfg.depth_bias,
                slope_scale: cfg.slope_bias,
                ..Default::default()
            },
        }),
        multisample: MultisampleState {
            count: samples,
            ..Default::default()
        },
        multiview: None,
        cache: None,
    })
}

struct Draw {
    image: String,
    vertices: Range<u32>,
    late: bool,
}

pub struct SurfaceStore {
    sampler: Sampler,
    root: Option<PathBuf>,
    images: HashMap<String, Option<BindGroup>>,
    versions: Versions,
    vertices: Option<Buffer>,
    draws: Vec<Draw>,
}

/// Uploads `image` with a full mip chain so dense tiling does not shimmer in the distance.
pub(super) fn upload(device: &Device, queue: &Queue, image: &image::RgbaImage) -> TextureView {
    upload_format(device, queue, image, TextureFormat::Rgba8UnormSrgb)
}

pub(super) fn upload_format(
    device: &Device,
    queue: &Queue,
    image: &image::RgbaImage,
    format: TextureFormat,
) -> TextureView {
    let limit = device.limits().max_texture_dimension_2d;
    let scaled;
    let image = if image.width().max(image.height()) > limit {
        scaled =
            image::imageops::thumbnail(image, image.width().min(limit), image.height().min(limit));
        &scaled
    } else {
        image
    };
    let (width, height) = image.dimensions();
    let levels = u32::BITS - width.max(height).leading_zeros();
    let texture = device.create_texture(&TextureDescriptor {
        label: Some("surface-image"),
        size: Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: levels,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format,
        usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let mut level = std::borrow::Cow::Borrowed(image);
    for mip in 0..levels {
        let size = Extent3d {
            width: level.width(),
            height: level.height(),
            depth_or_array_layers: 1,
        };
        queue.write_texture(
            ImageCopyTexture {
                texture: &texture,
                mip_level: mip,
                origin: Origin3d::ZERO,
                aspect: TextureAspect::All,
            },
            level.as_raw(),
            ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(size.width * 4),
                rows_per_image: None,
            },
            size,
        );
        if mip + 1 < levels {
            level = std::borrow::Cow::Owned(image::imageops::resize(
                level.as_ref(),
                (size.width / 2).max(1),
                (size.height / 2).max(1),
                image::imageops::FilterType::Triangle,
            ));
        }
    }
    texture.create_view(&Default::default())
}

impl SurfaceStore {
    pub fn new(device: &Device) -> Self {
        Self {
            sampler: device.create_sampler(&SamplerDescriptor {
                label: Some("surface-sampler"),
                address_mode_u: AddressMode::Repeat,
                address_mode_v: AddressMode::Repeat,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: FilterMode::Linear,
                anisotropy_clamp: style().surface.anisotropy.max(1),
                ..Default::default()
            }),
            root: None,
            images: HashMap::new(),
            versions: Versions::default(),
            vertices: None,
            draws: Vec::new(),
        }
    }

    pub fn prepare(
        &mut self,
        device: &Device,
        queue: &Queue,
        layout: &BindGroupLayout,
        scene: &Scene,
        frustum: &crate::cull::Frustum,
        skin: &super::skin::SkinFrame,
    ) {
        self.draws.clear();
        let assets = &scene.sky_settings.assets;
        if self.root != *assets {
            self.root.clone_from(assets);
            self.images.clear();
            self.versions = Versions::default();
        }
        let visible: Vec<_> = scene
            .surfaces
            .iter()
            .filter(|s| {
                let diagonal = s.corners[2] - s.corners[0];
                frustum.contains(s.corners[0] + diagonal / 2., diagonal.length() / 2.)
            })
            .collect();
        let needed: std::collections::HashSet<&str> = visible
            .iter()
            .map(|s| s.image.as_str())
            .chain(skin.batches.iter().filter_map(|d| d.color_map.as_deref()))
            .collect();
        self.images.retain(|name, _| {
            let keep = needed.contains(name.as_str());
            if !keep {
                self.versions.forget(name);
            }
            keep
        });
        self.versions.refresh(assets.as_deref(), |id| {
            self.images.remove(id);
        });
        for id in needed {
            if self.images.contains_key(id) {
                continue;
            }
            let sampler = &self.sampler;
            self.images.entry(id.to_owned()).or_insert_with(|| {
                let image = self.versions.load(assets.as_deref(), id)?;
                let view = upload(device, queue, &image);
                Some(device.create_bind_group(&BindGroupDescriptor {
                    label: Some("surface-bind"),
                    layout,
                    entries: &[
                        BindGroupEntry {
                            binding: 0,
                            resource: BindingResource::TextureView(&view),
                        },
                        BindGroupEntry {
                            binding: 1,
                            resource: BindingResource::Sampler(sampler),
                        },
                    ],
                }))
            });
        }
        let mut vertices = Vec::new();
        for surface in visible {
            let key = surface.image.clone();
            let bound = self.images.get(&key).and_then(Option::as_ref);
            if bound.is_none() {
                continue;
            }
            let color = [
                srgb_to_linear(surface.color.r),
                srgb_to_linear(surface.color.g),
                srgb_to_linear(surface.color.b),
                surface.alpha,
            ];
            let host = surface
                .host_color
                .map_or(-1.0, |c| srgb_to_linear(c.r.max(c.g).max(c.b)));
            let start = vertices.len() as u32;
            for i in TRIANGLES.into_iter().flatten() {
                vertices.push(Vertex {
                    position: surface.corners[i].to_array(),
                    normal: surface.normal.to_array(),
                    uv_host: surface.uv[i].extend(host).to_array(),
                    color,
                });
            }
            self.draws.push(Draw {
                image: key,
                vertices: start..vertices.len() as u32,
                late: surface.late,
            });
        }
        if vertices.is_empty() {
            self.vertices = None;
            return;
        }
        let bytes: &[u8] = bytemuck::cast_slice(&vertices);
        if self
            .vertices
            .as_ref()
            .is_none_or(|b| b.size() < bytes.len() as u64)
        {
            self.vertices = Some(device.create_buffer(&BufferDescriptor {
                label: Some("surface-vertices"),
                size: (bytes.len() as u64).next_power_of_two(),
                usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        queue.write_buffer(self.vertices.as_ref().unwrap(), 0, bytes);
    }

    pub(super) fn binding(&self, id: &str) -> Option<&BindGroup> {
        self.images.get(id)?.as_ref()
    }

    pub fn len(&self) -> usize {
        self.draws.len()
    }

    pub fn is_empty(&self) -> bool {
        self.draws.is_empty()
    }

    /// Draws either the quads on opaque hosts or, after the transparent pass, the `late` ones.
    /// The caller binds the scene group and the pipeline.
    pub fn draw<'a>(&'a self, pass: &mut RenderPass<'a>, late: bool) {
        let Some(vertices) = &self.vertices else {
            return;
        };
        pass.set_vertex_buffer(0, vertices.slice(..));
        for draw in self.draws.iter().filter(|d| d.late == late) {
            if let Some(Some(bind)) = self.images.get(&draw.image) {
                pass.set_bind_group(1, bind, &[]);
                pass.draw(draw.vertices.clone(), 0..1);
            }
        }
    }
}

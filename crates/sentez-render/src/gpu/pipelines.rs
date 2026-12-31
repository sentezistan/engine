//! Bind group layouts and render pipelines for the shadow, opaque, sky, transparent and post passes.

use super::geometry::Vertex;
use super::instances::INSTANCE_STRIDE;
use super::shaders;
use super::skin::{attributes, stride, INSTANCE_FORMATS, VERTEX_FORMATS};
use wgpu::*;

pub const HDR_FORMAT: TextureFormat = TextureFormat::Rgba16Float;
pub const DEPTH_FORMAT: TextureFormat = TextureFormat::Depth32Float;
pub const AO_FORMAT: TextureFormat = TextureFormat::Rg16Float;
pub const OUTPUT_FORMAT: TextureFormat = TextureFormat::Rgba8Unorm;

pub struct Layouts {
    pub scene: BindGroupLayout,
    pub shadow: BindGroupLayout,
    pub post: BindGroupLayout,
    /// Occlusion input, indexed by `multisampled`.
    pub ao: [BindGroupLayout; 2],
    pub skin: BindGroupLayout,
    pub mesh_maps: BindGroupLayout,
    pub surface: BindGroupLayout,
}

fn entry(binding: u32, visibility: ShaderStages, ty: BindingType) -> BindGroupLayoutEntry {
    BindGroupLayoutEntry {
        binding,
        visibility,
        ty,
        count: None,
    }
}

fn uniform() -> BindingType {
    BindingType::Buffer {
        ty: BufferBindingType::Uniform,
        has_dynamic_offset: false,
        min_binding_size: None,
    }
}

fn texture(dimension: TextureViewDimension, sample_type: TextureSampleType) -> BindingType {
    BindingType::Texture {
        sample_type,
        view_dimension: dimension,
        multisampled: false,
    }
}

impl Layouts {
    pub fn new(device: &Device) -> Self {
        let vf = ShaderStages::VERTEX_FRAGMENT;
        let f = ShaderStages::FRAGMENT;
        let float = TextureSampleType::Float { filterable: true };
        let scene = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("scene-bgl"),
            entries: &[
                entry(0, vf, uniform()),
                entry(1, f, uniform()),
                entry(
                    2,
                    f,
                    texture(TextureViewDimension::D2, TextureSampleType::Depth),
                ),
                entry(3, f, BindingType::Sampler(SamplerBindingType::Comparison)),
                entry(4, f, texture(TextureViewDimension::D2Array, float)),
                entry(5, f, texture(TextureViewDimension::D2Array, float)),
                entry(8, f, texture(TextureViewDimension::D2Array, float)),
                entry(7, f, texture(TextureViewDimension::D2, float)),
                entry(6, f, BindingType::Sampler(SamplerBindingType::Filtering)),
            ],
        });
        let shadow = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("shadow-bgl"),
            entries: &[entry(0, ShaderStages::VERTEX, uniform())],
        });
        let post = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("post-bgl"),
            entries: &[
                entry(0, f, uniform()),
                entry(1, f, texture(TextureViewDimension::D2, float)),
                entry(2, f, BindingType::Sampler(SamplerBindingType::Filtering)),
                entry(3, f, texture(TextureViewDimension::D2, float)),
            ],
        });
        let ao = [false, true].map(|multisampled| {
            device.create_bind_group_layout(&BindGroupLayoutDescriptor {
                label: Some("ao-bgl"),
                entries: &[
                    entry(0, f, uniform()),
                    entry(
                        1,
                        f,
                        BindingType::Texture {
                            sample_type: TextureSampleType::Depth,
                            view_dimension: TextureViewDimension::D2,
                            multisampled,
                        },
                    ),
                ],
            })
        });
        let skin = device.create_bind_group_layout(&BindGroupLayoutDescriptor {
            label: Some("skin-bgl"),
            entries: &[entry(
                0,
                ShaderStages::VERTEX,
                BindingType::Buffer {
                    ty: BufferBindingType::Storage { read_only: true },
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
            )],
        });
        Self {
            scene,
            shadow,
            post,
            ao,
            skin,
            mesh_maps: super::skin::material::layout(device),
            surface: super::surface::layout(device),
        }
    }
}

pub struct MeshPipelines {
    front: RenderPipeline,
    both: RenderPipeline,
}

impl MeshPipelines {
    pub fn select(&self, double_sided: bool) -> &RenderPipeline {
        if double_sided {
            &self.both
        } else {
            &self.front
        }
    }
}

pub struct Pipelines {
    pub shadow: RenderPipeline,
    pub opaque: RenderPipeline,
    pub transparent: RenderPipeline,
    /// Selection silhouette: same geometry, depth-tested, no depth write, alpha blended.
    pub outline: RenderPipeline,
    pub sky: RenderPipeline,
    pub post: RenderPipeline,
    pub ao: RenderPipeline,
    pub skin: MeshPipelines,
    pub skin_shadow: MeshPipelines,
    pub skin_outline: MeshPipelines,
    pub surface: RenderPipeline,
}

const VERTEX_ATTRS: [VertexAttribute; 2] = vertex_attr_array![0 => Float32x3, 1 => Float32x3];
const INSTANCE_ATTRS: [VertexAttribute; 6] = vertex_attr_array![
    2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4
];

fn buffers() -> [VertexBufferLayout<'static>; 2] {
    [
        VertexBufferLayout {
            array_stride: std::mem::size_of::<Vertex>() as u64,
            step_mode: VertexStepMode::Vertex,
            attributes: &VERTEX_ATTRS,
        },
        VertexBufferLayout {
            array_stride: INSTANCE_STRIDE,
            step_mode: VertexStepMode::Instance,
            attributes: &INSTANCE_ATTRS,
        },
    ]
}

fn depth_state(write: bool, compare: CompareFunction, bias: DepthBiasState) -> DepthStencilState {
    DepthStencilState {
        format: DEPTH_FORMAT,
        depth_write_enabled: write,
        depth_compare: compare,
        stencil: StencilState::default(),
        bias,
    }
}

fn module(device: &Device, label: &str, source: String) -> ShaderModule {
    device.create_shader_module(ShaderModuleDescriptor {
        label: Some(label),
        source: ShaderSource::Wgsl(source.into()),
    })
}

impl Pipelines {
    pub fn new(device: &Device, layouts: &Layouts, samples: u32) -> Self {
        let scene_mod = module(device, "scene", shaders::scene_source());
        let shadow_mod = module(device, "shadow", shaders::shadow_source());
        let post_mod = module(device, "post", shaders::post_source());
        let layout = |label: &str, bgl: &BindGroupLayout| {
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[bgl],
                push_constant_ranges: &[],
            })
        };
        let scene_layout = layout("scene-pl", &layouts.scene);
        let msaa = MultisampleState {
            count: samples,
            mask: !0,
            alpha_to_coverage_enabled: false,
        };
        let hdr_target = |blend: Option<BlendState>| {
            [Some(ColorTargetState {
                format: HDR_FORMAT,
                blend,
                write_mask: ColorWrites::ALL,
            })]
        };
        let premultiplied = BlendState {
            color: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
            alpha: BlendComponent {
                src_factor: BlendFactor::One,
                dst_factor: BlendFactor::OneMinusSrcAlpha,
                operation: BlendOperation::Add,
            },
        };
        let part = |label: &str, blend: Option<BlendState>, write: bool| {
            let targets = hdr_target(blend);
            let bufs = buffers();
            device.create_render_pipeline(&RenderPipelineDescriptor {
                label: Some(label),
                layout: Some(&scene_layout),
                vertex: VertexState {
                    module: &scene_mod,
                    entry_point: "vs_part",
                    compilation_options: Default::default(),
                    buffers: &bufs,
                },
                fragment: Some(FragmentState {
                    module: &scene_mod,
                    entry_point: "fs_part",
                    compilation_options: Default::default(),
                    targets: &targets,
                }),
                primitive: PrimitiveState {
                    cull_mode: Some(Face::Back),
                    ..Default::default()
                },
                depth_stencil: Some(depth_state(
                    write,
                    CompareFunction::Greater,
                    DepthBiasState::default(),
                )),
                multisample: msaa,
                multiview: None,
                cache: None,
            })
        };
        let outline_targets = hdr_target(Some(premultiplied));
        let outline_bufs = buffers();
        let outline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("outline"),
            layout: Some(&scene_layout),
            vertex: VertexState {
                module: &scene_mod,
                entry_point: "vs_part",
                compilation_options: Default::default(),
                buffers: &outline_bufs,
            },
            fragment: Some(FragmentState {
                module: &scene_mod,
                entry_point: "fs_outline",
                compilation_options: Default::default(),
                targets: &outline_targets,
            }),
            primitive: PrimitiveState {
                cull_mode: Some(Face::Back),
                ..Default::default()
            },
            depth_stencil: Some(depth_state(
                false,
                CompareFunction::GreaterEqual,
                DepthBiasState::default(),
            )),
            multisample: msaa,
            multiview: None,
            cache: None,
        });
        let sky_targets = hdr_target(None);
        let sky = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("sky"),
            layout: Some(&scene_layout),
            vertex: VertexState {
                module: &scene_mod,
                entry_point: "vs_sky",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &scene_mod,
                entry_point: "fs_sky",
                compilation_options: Default::default(),
                targets: &sky_targets,
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: Some(depth_state(
                false,
                CompareFunction::GreaterEqual,
                DepthBiasState::default(),
            )),
            multisample: msaa,
            multiview: None,
            cache: None,
        });
        let shadow_bufs = buffers();
        let shadow_layout = layout("shadow-pl", &layouts.shadow);
        let shadow = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_layout),
            vertex: VertexState {
                module: &shadow_mod,
                entry_point: "vs_shadow",
                compilation_options: Default::default(),
                buffers: &shadow_bufs,
            },
            fragment: None,
            primitive: PrimitiveState::default(),
            depth_stencil: Some(depth_state(
                true,
                CompareFunction::Less,
                DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            )),
            multisample: MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let post_layout = layout("post-pl", &layouts.post);
        let post_targets = [Some(ColorTargetState {
            format: OUTPUT_FORMAT,
            blend: None,
            write_mask: ColorWrites::ALL,
        })];
        let post = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("post"),
            layout: Some(&post_layout),
            vertex: VertexState {
                module: &post_mod,
                entry_point: "vs_post",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &post_mod,
                entry_point: "fs_post",
                compilation_options: Default::default(),
                targets: &post_targets,
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        let skin_pl = |label: &str, first: &BindGroupLayout| {
            device.create_pipeline_layout(&PipelineLayoutDescriptor {
                label: Some(label),
                bind_group_layouts: &[first, &layouts.skin, &layouts.surface, &layouts.mesh_maps],
                push_constant_ranges: &[],
            })
        };
        let skin_scene_pl = skin_pl("skin-pl", &layouts.scene);
        let skin_shadow_pl = skin_pl("skin-shadow-pl", &layouts.shadow);
        let vertex_attrs = attributes(0, VERTEX_FORMATS);
        let instance_attrs = attributes(VERTEX_FORMATS.len() as u32, INSTANCE_FORMATS);
        let skin_pipeline = |label: &str,
                             pl: &PipelineLayout,
                             module: &ShaderModule,
                             vs: &str,
                             fs: Option<&str>,
                             blend: Option<BlendState>,
                             depth: DepthStencilState,
                             samples: MultisampleState| {
            let targets = hdr_target(blend);
            let bufs = [
                VertexBufferLayout {
                    array_stride: stride(VERTEX_FORMATS),
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attrs,
                },
                VertexBufferLayout {
                    array_stride: stride(INSTANCE_FORMATS),
                    step_mode: VertexStepMode::Instance,
                    attributes: &instance_attrs,
                },
            ];
            let build = |cull_mode| {
                device.create_render_pipeline(&RenderPipelineDescriptor {
                    label: Some(label),
                    layout: Some(pl),
                    vertex: VertexState {
                        module,
                        entry_point: vs,
                        compilation_options: Default::default(),
                        buffers: &bufs,
                    },
                    fragment: fs.map(|entry_point| FragmentState {
                        module,
                        entry_point,
                        compilation_options: Default::default(),
                        targets: &targets,
                    }),
                    primitive: PrimitiveState {
                        cull_mode,
                        ..Default::default()
                    },
                    depth_stencil: Some(depth.clone()),
                    multisample: samples,
                    multiview: None,
                    cache: None,
                })
            };
            MeshPipelines {
                front: build(Some(Face::Back)),
                both: build(None),
            }
        };
        let skin = skin_pipeline(
            "skin",
            &skin_scene_pl,
            &scene_mod,
            "vs_skin",
            Some("fs_skin"),
            Some(BlendState::ALPHA_BLENDING),
            depth_state(true, CompareFunction::Greater, DepthBiasState::default()),
            msaa,
        );
        let skin_outline = skin_pipeline(
            "skin-outline",
            &skin_scene_pl,
            &scene_mod,
            "vs_skin",
            Some("fs_outline"),
            Some(premultiplied),
            depth_state(
                false,
                CompareFunction::GreaterEqual,
                DepthBiasState::default(),
            ),
            msaa,
        );
        let skin_shadow = skin_pipeline(
            "skin-shadow",
            &skin_shadow_pl,
            &shadow_mod,
            "vs_skin_shadow",
            None,
            None,
            depth_state(
                true,
                CompareFunction::Less,
                DepthBiasState {
                    constant: 2,
                    slope_scale: 2.0,
                    clamp: 0.0,
                },
            ),
            MultisampleState::default(),
        );
        let ao_mod = module(device, "ao", shaders::ao_source(samples > 1));
        let ao_layout = layout("ao-pl", &layouts.ao[usize::from(samples > 1)]);
        let ao = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("ambient-occlusion"),
            layout: Some(&ao_layout),
            vertex: VertexState {
                module: &ao_mod,
                entry_point: "vs_ao",
                compilation_options: Default::default(),
                buffers: &[],
            },
            fragment: Some(FragmentState {
                module: &ao_mod,
                entry_point: "fs_ao",
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format: AO_FORMAT,
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            multiview: None,
            cache: None,
        });
        Self {
            ao,
            surface: super::surface::pipeline(device, &layouts.scene, &layouts.surface, samples),
            skin,
            skin_shadow,
            skin_outline,
            shadow,
            opaque: part("opaque", None, true),
            transparent: part("transparent", Some(premultiplied), false),
            outline,
            sky,
            post,
        }
    }
}

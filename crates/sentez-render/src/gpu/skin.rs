//! GPU side of skinned meshes. Vertex and index buffers exist once per asset; every instance only
//! adds a slice of the shared palette storage buffer, so drawing many copies stays cheap.

use super::settings::config;
use crate::cull::Frustum;
use crate::skinned::{SkinVertex, SkinnedAsset, SkinnedDraw};
use sentez_types::glam::{Mat4, Vec3};
use sentez_types::InstanceId;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;
mod geometry;
pub(super) mod material;
use crate::skinned::PbrOverrides;
use wgpu::*;

/// Vertex stream layout, in the order `pack` writes it and `vs_skin` reads it.
pub const VERTEX_FORMATS: &[VertexFormat] = &[
    VertexFormat::Float32x3,
    VertexFormat::Float32x3,
    VertexFormat::Uint16x4,
    VertexFormat::Float32x4,
    VertexFormat::Float32x4,
    VertexFormat::Float32x2,
    VertexFormat::Float32x2,
];
/// First palette entry, opacity bits and RGB multiplier.
pub const INSTANCE_FORMATS: &[VertexFormat] = &[VertexFormat::Uint32x2, VertexFormat::Float32x3];

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct SkinInstance {
    base: u32,
    opacity: f32,
    red: f32,
    green: f32,
    blue: f32,
}
const MATRIX_BYTES: u64 = std::mem::size_of::<Mat4>() as u64;

pub fn stride(formats: &[VertexFormat]) -> u64 {
    formats.iter().map(|f| f.size()).sum()
}

/// Tightly packed attributes with consecutive shader locations starting at `first_location`.
pub fn attributes(first_location: u32, formats: &[VertexFormat]) -> Vec<VertexAttribute> {
    let mut offset = 0;
    formats
        .iter()
        .zip(first_location..)
        .map(|(&format, shader_location)| {
            let attribute = VertexAttribute {
                format,
                offset,
                shader_location,
            };
            offset += format.size();
            attribute
        })
        .collect()
}

pub fn pack(vertices: &[SkinVertex]) -> Vec<u8> {
    let mut bytes = vec![0; vertices.len() * stride(VERTEX_FORMATS) as usize];
    pack_into(vertices, &mut bytes);
    bytes
}
fn pack_into(vertices: &[SkinVertex], out: &mut [u8]) {
    let mut offset = 0;
    let mut write = |bytes: &[u8]| {
        let end = offset + bytes.len();
        out[offset..end].copy_from_slice(bytes);
        offset = end;
    };
    for v in vertices {
        write(bytemuck::bytes_of(&v.position.to_array()));
        write(bytemuck::bytes_of(&v.normal.to_array()));
        write(bytemuck::bytes_of(&v.joints.to_array()));
        write(bytemuck::bytes_of(&v.weights.to_array()));
        write(bytemuck::bytes_of(&v.color.to_array()));
        write(bytemuck::bytes_of(&v.pbr.to_array()));
        write(bytemuck::bytes_of(&v.uv.to_array()));
    }
    debug_assert_eq!(offset, out.len());
}
fn vertex_buffer(device: &Device, vertices: &[SkinVertex]) -> Buffer {
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("skin-vertices"),
        size: vertices.len() as u64 * stride(VERTEX_FORMATS),
        usage: BufferUsages::VERTEX,
        mapped_at_creation: true,
    });
    pack_into(vertices, &mut buffer.slice(..).get_mapped_range_mut());
    buffer.unmap();
    buffer
}

pub struct SkinMesh {
    bytes: usize,
    geometry: Vec<geometry::Geometry>,
    materials: material::Cache,
    textures: HashMap<Option<usize>, BindGroup>,
}

pub struct SkinBatch {
    pbr_maps: PbrOverrides,
    pub(super) color_map: Option<String>,
    pub key: u64,
    pub instances: Range<u32>,
    shadow_end: u32,
    double_sided: bool,
    pub triangles: u32,
    draws: u32,
}

/// Visible skinned instances of one frame, grouped by asset.
#[derive(Default)]
pub struct SkinFrame {
    pub batches: Vec<SkinBatch>,
    pub assets: Vec<Arc<SkinnedAsset>>,
    pub instances: Vec<SkinInstance>,
    /// Column-major matrices of every visible instance, back to back.
    pub palettes: Vec<f32>,
    pub matrices: u32,
    /// Batch and instance index of every selected instance.
    pub selected: Vec<(usize, u32)>,
    pub bounds: Vec<(Vec3, f32)>,
    pub signature: u64,
    pub culled: usize,
}

impl SkinFrame {
    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn build(draws: &[SkinnedDraw], frustum: &Frustum, selection: &[InstanceId]) -> Self {
        let mut visible = Vec::new();
        let mut culled = 0;
        for d in draws {
            let (lo, hi) = d.asset.bounds(&d.palette);
            let (center, radius) = (lo.midpoint(hi), (hi - lo).length() / 2.0);
            if frustum.contains(center, radius) {
                visible.push((d, center, radius));
            } else {
                culled += 1;
            }
        }
        visible.sort_by(|(a, ..), (b, ..)| {
            a.asset
                .key
                .cmp(&b.asset.key)
                .then_with(|| a.color_map.cmp(&b.color_map))
                .then_with(|| a.pbr_maps.cmp(&b.pbr_maps))
                .then_with(|| a.double_sided.cmp(&b.double_sided))
                .then_with(|| b.cast_shadow.cmp(&a.cast_shadow))
        });
        let selected: std::collections::HashSet<_> = selection.iter().copied().collect();
        let mut frame = SkinFrame {
            culled,
            ..Default::default()
        };
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        for (d, center, radius) in visible {
            let index = frame.instances.len() as u32;
            let base = frame.matrices;
            let new_asset = frame.batches.last().is_none_or(|b| b.key != d.asset.key);
            if new_asset
                || frame.batches.last().is_some_and(|b| {
                    b.color_map != d.color_map
                        || b.pbr_maps != d.pbr_maps
                        || b.double_sided != d.double_sided
                })
            {
                frame.batches.push(SkinBatch {
                    pbr_maps: d.pbr_maps.clone(),
                    color_map: d.color_map.clone(),
                    key: d.asset.key,
                    instances: index..index,
                    shadow_end: index,
                    double_sided: d.double_sided,
                    triangles: d.asset.triangle_count(),
                    draws: d.asset.surfaces.len() as u32,
                });
                d.double_sided.hash(&mut hasher);
                d.pbr_maps.hash(&mut hasher);
                d.color_map.hash(&mut hasher);
                if new_asset {
                    frame.assets.push(d.asset.clone());
                }
            }
            if let Some(b) = frame.batches.last_mut() {
                b.instances.end = index + 1;
                if d.cast_shadow {
                    b.shadow_end = index + 1;
                }
            }
            frame.instances.push(SkinInstance {
                base,
                opacity: d.opacity,
                red: d.tint.x,
                green: d.tint.y,
                blue: d.tint.z,
            });
            d.tint.to_array().map(f32::to_bits).hash(&mut hasher);
            d.opacity.to_bits().hash(&mut hasher);
            d.cast_shadow.hash(&mut hasher);
            d.asset.key.hash(&mut hasher);
            for m in d.palette.iter() {
                frame.palettes.extend_from_slice(&m.to_cols_array());
            }
            frame.matrices += d.palette.len() as u32;
            if selected.contains(&d.id) {
                frame.selected.push((frame.batches.len() - 1, index));
            }
            frame.bounds.push((center, radius));
        }
        frame
            .palettes
            .iter()
            .for_each(|f| f.to_bits().hash(&mut hasher));
        frame.signature = hasher.finish();
        frame
    }

    /// Draw calls and triangles for shadow casters only.
    pub fn shadow_tally(&self) -> (u32, u64) {
        let mut draws = 0;
        let mut triangles = 0;
        for b in &self.batches {
            let count = b.shadow_end - b.instances.start;
            if count > 0 {
                draws += b.draws;
                triangles += u64::from(count) * u64::from(b.triangles);
            }
        }
        (draws, triangles)
    }

    pub fn tally(&self) -> (u32, u64) {
        let draws = self.batches.iter().map(|b| b.draws).sum();
        let tris = self
            .batches
            .iter()
            .map(|b| b.triangles as u64 * b.instances.len() as u64)
            .sum();
        (draws, tris)
    }
}

pub struct SkinStore {
    meshes: HashMap<u64, SkinMesh>,
    palettes: Buffer,
    palette_capacity: u64,
    instances: Buffer,
    instance_capacity: u64,
    pub bind: BindGroup,
    uploaded: Vec<u8>,
}

fn palette_buffer(device: &Device, matrices: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("skin-palettes"),
        size: matrices * MATRIX_BYTES,
        usage: BufferUsages::STORAGE | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn instance_buffer(device: &Device, count: u64) -> Buffer {
    device.create_buffer(&BufferDescriptor {
        label: Some("skin-instances"),
        size: count * stride(INSTANCE_FORMATS),
        usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}

fn bind_group(device: &Device, layout: &BindGroupLayout, palettes: &Buffer) -> BindGroup {
    device.create_bind_group(&BindGroupDescriptor {
        label: Some("skin-bind"),
        layout,
        entries: &[BindGroupEntry {
            binding: 0,
            resource: palettes.as_entire_binding(),
        }],
    })
}

fn mesh_textures(
    device: &Device,
    queue: &Queue,
    layout: &BindGroupLayout,
    asset: &SkinnedAsset,
) -> HashMap<Option<usize>, BindGroup> {
    let sampler = device.create_sampler(&SamplerDescriptor {
        address_mode_u: AddressMode::Repeat,
        address_mode_v: AddressMode::Repeat,
        mag_filter: FilterMode::Linear,
        min_filter: FilterMode::Linear,
        mipmap_filter: FilterMode::Linear,
        ..Default::default()
    });
    let mut textures = HashMap::new();
    for &(_, key) in &asset.surfaces {
        let key = key.color;
        textures.entry(key).or_insert_with(|| {
            let pixels = key
                .and_then(|i| asset.images.get(&i))
                .map(std::borrow::Cow::Borrowed)
                .unwrap_or_else(|| {
                    std::borrow::Cow::Owned(image::RgbaImage::from_pixel(
                        1,
                        1,
                        image::Rgba(u32::MAX.to_le_bytes()),
                    ))
                });
            let view = super::surface::upload(device, queue, pixels.as_ref());
            device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout,
                entries: &[
                    BindGroupEntry {
                        binding: 0,
                        resource: BindingResource::TextureView(&view),
                    },
                    BindGroupEntry {
                        binding: 1,
                        resource: BindingResource::Sampler(&sampler),
                    },
                ],
            })
        });
    }
    textures
}

impl SkinStore {
    pub fn new(device: &Device, layout: &BindGroupLayout) -> Self {
        let skinning = &config().skinning;
        let palettes = palette_buffer(device, skinning.initial_palette_matrices);
        Self {
            meshes: HashMap::new(),
            bind: bind_group(device, layout, &palettes),
            palettes,
            palette_capacity: skinning.initial_palette_matrices,
            instances: instance_buffer(device, skinning.initial_instances),
            instance_capacity: skinning.initial_instances,
            uploaded: Vec::new(),
        }
    }

    pub fn mesh_count(&self) -> usize {
        self.meshes.len()
    }

    /// Uploads meshes seen for the first time and this frame's palettes and instances.
    /// Returns whether the palette bytes changed.
    pub fn upload(
        &mut self,
        device: &Device,
        queue: &Queue,
        layouts: &super::pipelines::Layouts,
        root: Option<&std::path::Path>,
        frame: &SkinFrame,
    ) -> bool {
        if self.meshes.values().map(|m| m.bytes).sum::<usize>()
            + frame
                .assets
                .iter()
                .filter(|a| !self.meshes.contains_key(&a.key))
                .map(|a| a.bytes())
                .sum::<usize>()
            > crate::mesh_part::POLICY.gpu_bytes
        {
            let active: std::collections::HashSet<_> = frame.assets.iter().map(|a| a.key).collect();
            self.meshes.retain(|k, _| active.contains(k));
        }
        let mut batches = frame.batches.iter().peekable();
        for asset in &frame.assets {
            let mesh = self.meshes.entry(asset.key).or_insert_with(|| SkinMesh {
                bytes: asset.bytes(),
                geometry: geometry::build(device, asset),
                textures: mesh_textures(device, queue, &layouts.surface, asset),
                materials: material::Cache::default(),
            });
            mesh.materials.begin(root);
            while let Some(batch) = batches.next_if(|b| b.key == asset.key) {
                mesh.materials
                    .prepare(device, queue, &layouts.mesh_maps, asset, &batch.pbr_maps);
            }
            mesh.materials.finish();
        }
        let matrices = frame.matrices as u64;
        if matrices > self.palette_capacity {
            self.palette_capacity = matrices.next_power_of_two();
            self.palettes = palette_buffer(device, self.palette_capacity);
            self.bind = bind_group(device, &layouts.skin, &self.palettes);
            self.uploaded.clear();
        }
        let count = frame.instances.len() as u64;
        if count > self.instance_capacity {
            self.instance_capacity = count.next_power_of_two();
            self.instances = instance_buffer(device, self.instance_capacity);
        }
        let bytes: &[u8] = bytemuck::cast_slice(&frame.palettes);
        let changed = !bytes.is_empty() && self.uploaded != bytes;
        if changed {
            queue.write_buffer(&self.palettes, 0, bytes);
            self.uploaded.clear();
            self.uploaded.extend_from_slice(bytes);
        }
        if !frame.instances.is_empty() {
            queue.write_buffer(&self.instances, 0, bytemuck::cast_slice(&frame.instances));
        }
        changed
    }

    pub fn draw<'a>(
        &'a self,
        pass: &mut RenderPass<'a>,
        frame: &SkinFrame,
        pipelines: &'a super::pipelines::MeshPipelines,
        surfaces: &'a super::surface::SurfaceStore,
    ) {
        for b in &frame.batches {
            pass.set_pipeline(pipelines.select(b.double_sided));
            self.draw_range(pass, b, b.instances.clone(), surfaces);
        }
    }

    pub fn draw_shadows<'a>(
        &'a self,
        pass: &mut RenderPass<'a>,
        frame: &SkinFrame,
        pipelines: &'a super::pipelines::MeshPipelines,
        surfaces: &'a super::surface::SurfaceStore,
    ) {
        for b in &frame.batches {
            if b.instances.start < b.shadow_end {
                pass.set_pipeline(pipelines.select(b.double_sided));
                self.draw_range(pass, b, b.instances.start..b.shadow_end, surfaces);
            }
        }
    }

    pub fn draw_selected<'a>(
        &'a self,
        pass: &mut RenderPass<'a>,
        frame: &SkinFrame,
        pipelines: &'a super::pipelines::MeshPipelines,
        surfaces: &'a super::surface::SurfaceStore,
    ) {
        for &(batch, index) in &frame.selected {
            pass.set_pipeline(pipelines.select(frame.batches[batch].double_sided));
            self.draw_range(pass, &frame.batches[batch], index..index + 1, surfaces);
        }
    }

    fn draw_range<'a>(
        &'a self,
        pass: &mut RenderPass<'a>,
        batch: &SkinBatch,
        instances: Range<u32>,
        surfaces: &'a super::surface::SurfaceStore,
    ) {
        let override_map = batch
            .color_map
            .as_deref()
            .and_then(|id| surfaces.binding(id));
        let Some(mesh) = self.meshes.get(&batch.key) else {
            return;
        };
        for chunk in &mesh.geometry {
            pass.set_vertex_buffer(0, chunk.vertices.slice(..));
            pass.set_vertex_buffer(1, self.instances.slice(..));
            pass.set_index_buffer(chunk.indices.slice(..), IndexFormat::Uint32);
            for (range, key) in &chunk.surfaces {
                pass.set_bind_group(
                    2,
                    override_map.unwrap_or_else(|| &mesh.textures[&key.color]),
                    &[],
                );
                pass.set_bind_group(3, mesh.materials.binding(&batch.pbr_maps, *key), &[]);
                pass.draw_indexed(range.clone(), 0, instances.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn material_batches_share_geometry_and_keep_selection_indices() {
        let asset =
            crate::prepare_mesh("test.obj", b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n").unwrap();
        let draw = |id, map: &str| SkinnedDraw {
            id: InstanceId(id),
            pbr_maps: Default::default(),
            color_map: Some(map.to_owned()),
            tint: Vec3::ONE,
            opacity: 1.,
            cast_shadow: true,
            double_sided: false,
            palette: crate::skinned::DrawTransform::Rigid(Mat4::IDENTITY),
            asset: asset.clone(),
        };
        let draws = [draw(1, "a"), draw(2, "b"), draw(3, "a")];
        let frame = SkinFrame::build(
            &draws,
            &Frustum::from_view_proj(Mat4::IDENTITY),
            &[InstanceId(2)],
        );
        assert_eq!(frame.assets.len(), 1);
        assert_eq!(frame.batches.len(), 2);
        assert_eq!(frame.selected, [(1, 2)]);
        assert_eq!(frame.tally(), (2, 3));
        let mut split = draws;
        split[0].cast_shadow = false;
        let shadow = SkinFrame::build(&split, &Frustum::from_view_proj(Mat4::IDENTITY), &[]);
        assert_eq!(shadow.tally(), frame.tally());
        assert_eq!(shadow.shadow_tally(), (2, 2));
        assert_ne!(shadow.signature, frame.signature);
        split[0].cast_shadow = true;
        split[0].pbr_maps.normal = Some("different.png".to_owned());
        let mapped = SkinFrame::build(&split, &Frustum::from_view_proj(Mat4::IDENTITY), &[]);
        assert_eq!(mapped.assets.len(), 1);
        assert_eq!(mapped.batches.len(), 3);
        assert_ne!(mapped.signature, frame.signature);
    }

    #[test]
    fn packed_vertices_match_the_declared_stride() {
        assert_eq!(
            std::mem::size_of::<SkinInstance>() as u64,
            stride(INSTANCE_FORMATS)
        );
        let v = SkinVertex {
            position: Vec3::ONE,
            normal: Vec3::Y,
            joints: Default::default(),
            weights: sentez_types::glam::Vec4::X,
            color: sentez_types::glam::Vec4::ONE,
            pbr: Default::default(),
            uv: Default::default(),
        };
        assert_eq!(pack(&[v, v]).len() as u64, 2 * stride(VERTEX_FORMATS));
    }

    #[test]
    fn attributes_are_tight_and_consecutive() {
        let a = attributes(3, VERTEX_FORMATS);
        assert_eq!(a[0].offset, 0);
        for w in a.windows(2) {
            assert_eq!(w[1].offset, w[0].offset + w[0].format.size());
            assert_eq!(w[1].shader_location, w[0].shader_location + 1);
        }
        assert_eq!(a[0].shader_location, 3);
    }
}

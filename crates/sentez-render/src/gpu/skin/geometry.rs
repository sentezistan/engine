//! Split only when a mesh exceeds the adapter's per-buffer limit. Keep surface order.
use super::{stride, vertex_buffer, VERTEX_FORMATS};
use crate::skinned::{SkinVertex, SkinnedAsset, INDICES_PER_TRIANGLE as N};
use std::ops::Range;
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    Buffer, BufferUsages, Device,
};
type Surface = (Range<u32>, crate::skinned::MeshMaps);
pub(super) struct Geometry {
    pub vertices: Buffer,
    pub indices: Buffer,
    pub surfaces: Vec<Surface>,
}
fn upload(
    device: &Device,
    vertices: &[SkinVertex],
    indices: &[u32],
    surfaces: Vec<Surface>,
) -> Geometry {
    Geometry {
        vertices: vertex_buffer(device, vertices),
        indices: device.create_buffer_init(&BufferInitDescriptor {
            label: Some("skin-indices"),
            contents: bytemuck::cast_slice(indices),
            usage: BufferUsages::INDEX,
        }),
        surfaces,
    }
}
pub(super) fn build(device: &Device, asset: &SkinnedAsset) -> Vec<Geometry> {
    let limit = device.limits().max_buffer_size as usize;
    let max_vertices = limit / stride(VERTEX_FORMATS) as usize;
    let max_indices = limit / std::mem::size_of::<u32>();
    if asset.vertices.len() <= max_vertices && asset.indices.len() <= max_indices {
        return vec![upload(
            device,
            &asset.vertices,
            &asset.indices,
            asset.surfaces.clone(),
        )];
    }
    let mut chunks = Vec::new();
    split(asset, max_vertices, max_indices, |v, i, s| {
        chunks.push(upload(device, v, i, s))
    });
    chunks
}
fn split(
    asset: &SkinnedAsset,
    max_vertices: usize,
    max_indices: usize,
    mut emit: impl FnMut(&[SkinVertex], &[u32], Vec<Surface>),
) {
    let mut vertices = Vec::new();
    let mut indices = Vec::new();
    let mut surfaces: Vec<Surface> = Vec::new();
    let mut local = vec![u32::MAX; asset.vertices.len()];
    for (range, texture) in &asset.surfaces {
        for triangle in asset.indices[range.start as usize..range.end as usize]
            .as_chunks::<N>()
            .0
        {
            if indices.len() + N > max_indices || vertices.len() + N > max_vertices {
                emit(&vertices, &indices, std::mem::take(&mut surfaces));
                vertices.clear();
                indices.clear();
                local.fill(u32::MAX);
            }
            let start = indices.len() as u32;
            for &i in triangle {
                let index = &mut local[i as usize];
                if *index == u32::MAX {
                    *index = vertices.len() as u32;
                    vertices.push(asset.vertices[i as usize]);
                }
                indices.push(*index);
            }
            let end = indices.len() as u32;
            match surfaces.last_mut() {
                Some((previous, key)) if key == texture => previous.end = end,
                _ => surfaces.push((start..end, *texture)),
            }
        }
    }
    if !indices.is_empty() {
        emit(&vertices, &indices, surfaces);
    }
}
#[test]
fn small_buffers_keep_every_triangle() {
    let model = crate::prepare_mesh(
        "quad.obj",
        b"v 0 0 0\nv 1 0 0\nv 0 1 0\nv 1 1 0\nf 1 2 3\nf 2 4 3\n",
    )
    .unwrap();
    let mut count = 0;
    split(&model, N, N, |v, i, s| {
        assert_eq!(v.len(), N);
        assert_eq!(i, &[0, 1, 2]);
        assert_eq!(s[0].0, 0..N as u32);
        count += 1;
    });
    assert_eq!(count, 2);
}

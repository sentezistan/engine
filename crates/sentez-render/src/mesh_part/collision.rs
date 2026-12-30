use super::{HashMap, SkinnedAsset, Vec3};
use sentez_types::{spatial::CollisionMesh, Vector3};

/// Rendering splits vertices at UV seams and hard normals. Collision needs positions only.
pub(super) fn compact(asset: &SkinnedAsset, scale: Vec3, limit: usize) -> Option<CollisionMesh> {
    let mut unique = HashMap::with_capacity(limit.min(asset.indices.len()));
    let mut vertices = Vec::with_capacity(unique.capacity().min(limit));
    let mut indices = Vec::with_capacity(asset.indices.len());
    for &index in &asset.indices {
        let position = asset.vertices.get(index as usize)?.position;
        let key = position
            .to_array()
            .map(|x| if x == 0.0 { 0 } else { x.to_bits() });
        let next = vertices.len() as u32;
        let slot = *unique.entry(key).or_insert(next);
        if slot == next {
            if vertices.len() == limit {
                return None;
            }
            vertices.push(Vector3::from_glam(position * scale));
        }
        indices.push(slot);
    }
    Some(CollisionMesh { vertices, indices })
}

/// Preserve actual supporting vertices in one traversal, without inventing box corners.
pub(super) fn extrema(asset: &SkinnedAsset, scale: Vec3, out: &mut Vec<Vector3>) {
    let mut bounds = [[asset.vertices[0].position; 2]; Vec3::AXES.len()];
    for vertex in &asset.vertices {
        let p = vertex.position;
        for (axis, pair) in bounds.iter_mut().enumerate() {
            if p[axis] < pair[0][axis] {
                pair[0] = p;
            }
            if p[axis] > pair[1][axis] {
                pair[1] = p;
            }
        }
    }
    for point in bounds.into_iter().flatten() {
        let scaled = Vector3::from_glam(point * scale);
        if !out.contains(&scaled) {
            out.push(scaled);
        }
    }
}

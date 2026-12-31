use super::{HashMap, SkinnedAsset, Vec3, POLICY};
use sentez_types::{spatial::CollisionMesh, Vector3};
use std::collections::HashSet;

/// Rendering splits vertices at UV seams and hard normals. Collision needs positions only.
pub(super) fn compact(
    asset: &SkinnedAsset,
    scale: Vec3,
    limit: usize,
    index_limit: usize,
) -> Option<CollisionMesh> {
    std::iter::once(0)
        .chain(POLICY.collision_grids.iter().copied())
        .find_map(|grid| remap(asset, scale, limit, index_limit, grid))
}

const FACE: usize = 3;

fn remap(
    asset: &SkinnedAsset,
    scale: Vec3,
    limit: usize,
    index_limit: usize,
    grid: u32,
) -> Option<CollisionMesh> {
    if !asset.indices.len().is_multiple_of(FACE) {
        return None;
    }
    let span = (asset.bind_max - asset.bind_min).max(Vec3::splat(f32::MIN_POSITIVE));
    let mut unique = HashMap::with_capacity(limit.min(asset.indices.len()));
    let mut vertices = Vec::with_capacity(unique.capacity().min(limit));
    let mut indices = Vec::with_capacity(asset.indices.len().min(index_limit));
    let mut faces = HashSet::new();
    for triangle in asset.indices.as_chunks::<FACE>().0 {
        let mut face = [0; FACE];
        for (slot, &index) in face.iter_mut().zip(triangle) {
            let position = asset.vertices.get(index as usize)?.position;
            let point = if grid == 0 {
                position
            } else {
                let cell = ((position - asset.bind_min) / span * grid as f32).round();
                asset.bind_min + (cell / grid as f32) * span
            };
            let key = point
                .to_array()
                .map(|x| if x == 0.0 { 0 } else { x.to_bits() });
            let next = u32::try_from(vertices.len()).ok()?;
            *slot = *unique.entry(key).or_insert(next);
            if *slot == next {
                if vertices.len() == limit {
                    return None;
                }
                vertices.push(Vector3::from_glam(point * scale));
            }
        }
        let [a, b, c] = face;
        if a == b || b == c || a == c {
            continue;
        }
        let mut key = face;
        key.sort_unstable();
        if faces.insert(key) {
            if indices.len() + FACE > index_limit {
                return None;
            }
            indices.extend(face);
        }
    }
    if indices.is_empty() || (grid != 0 && !closed(&indices)) {
        return None;
    }
    Some(CollisionMesh { vertices, indices })
}

/// Every edge of a closed oriented triangle surface has two opposite traversals.
fn closed(indices: &[u32]) -> bool {
    let mut edges = HashMap::new();
    for &[a, b, c] in indices.as_chunks::<FACE>().0 {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let directions = edges
                .entry((from.min(to), from.max(to)))
                .or_insert([false; 2]);
            let side = usize::from(from < to);
            if directions[side] {
                return false;
            }
            directions[side] = true;
        }
    }
    edges.values().all(|pair| pair[0] && pair[1])
}

#[cfg(test)]
mod tests;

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

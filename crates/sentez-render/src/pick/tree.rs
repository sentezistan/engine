//! Bind-space acceleration shared by all instances of a rigid model.
use super::{slab, triangle, Ray, Vec3};
use crate::skinned::{SkinVertex, INDICES_PER_TRIANGLE as N};
type Tri = [u32; N];
#[derive(Clone, Debug, Default)]
pub(crate) struct Tree {
    nodes: Vec<Node>,
    order: Vec<u32>,
}
#[derive(Clone, Debug)]
struct Node {
    lo: Vec3,
    hi: Vec3,
    range: std::ops::Range<usize>,
    children: Option<[usize; 2]>,
}
impl Tree {
    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(self.nodes.as_slice()) + std::mem::size_of_val(self.order.as_slice())
    }
    pub fn build(v: &[SkinVertex], indices: &[u32]) -> Self {
        let tris = indices.as_chunks::<N>().0;
        let mut tree = Self {
            nodes: Vec::new(),
            order: (0..tris.len() as u32).collect(),
        };
        if !tris.is_empty() {
            tree.split(v, tris, 0..tris.len());
        }
        tree
    }
    fn split(&mut self, v: &[SkinVertex], tris: &[Tri], range: std::ops::Range<usize>) -> usize {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for &id in &self.order[range.clone()] {
            for i in tris[id as usize] {
                let p = v[i as usize].position;
                lo = lo.min(p);
                hi = hi.max(p);
            }
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            lo,
            hi,
            range: range.clone(),
            children: None,
        });
        if range.len() > crate::mesh_part::POLICY.leaf_triangles.max(1) {
            let extent = hi - lo;
            let axis = (0..N)
                .max_by(|&a, &b| extent[a].total_cmp(&extent[b]))
                .unwrap();
            let center = |id: &u32| {
                tris[*id as usize]
                    .iter()
                    .map(|&i| v[i as usize].position[axis])
                    .sum::<f32>()
            };
            let half = range.len() / 2;
            let mid = range.start + half;
            self.order[range.clone()]
                .select_nth_unstable_by(half, |a, b| center(a).total_cmp(&center(b)));
            let children = [
                self.split(v, tris, range.start..mid),
                self.split(v, tris, mid..range.end),
            ];
            self.nodes[index].children = Some(children);
        }
        index
    }
    pub fn hit(&self, v: &[SkinVertex], indices: &[u32], ray: Ray) -> Option<f32> {
        let mut best = f32::INFINITY;
        self.visit(0, v, indices.as_chunks::<N>().0, ray, &mut best);
        best.is_finite().then_some(best)
    }
    fn visit(&self, i: usize, v: &[SkinVertex], tris: &[Tri], ray: Ray, best: &mut f32) {
        let Some(node) = self.nodes.get(i) else {
            return;
        };
        if slab(
            ray.origin - (node.lo + node.hi) / 2.,
            ray.dir,
            (node.hi - node.lo) / 2.,
        )
        .is_none_or(|d| d > *best)
        {
            return;
        }
        if let Some(children) = node.children {
            for child in children {
                self.visit(child, v, tris, ray, best);
            }
        } else {
            for &id in &self.order[node.range.clone()] {
                let [a, b, c] = tris[id as usize].map(|i| v[i as usize].position);
                if let Some(t) = triangle(ray, a, b, c) {
                    *best = best.min(t);
                }
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_direction_retains_world_distance() {
        let ray = Ray {
            origin: Vec3::new(0.25, 0.25, 1.),
            dir: -Vec3::Z / 2.,
        };
        assert_eq!(triangle(ray, Vec3::ZERO, Vec3::X, Vec3::Y), Some(2.));
    }
}

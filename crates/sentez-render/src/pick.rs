use crate::camera::Ray;
use crate::scene::Scene;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, InstanceId, Vector3};

/// Nearest part hit by `ray`, with distance. Skinned surfaces use the current draw palette.
pub fn pick(scene: &Scene, ray: Ray) -> Option<(InstanceId, f32)> {
    let mut best: Option<(InstanceId, f32)> = None;
    for p in &scene.parts {
        if let Some(t) = hit(&p.cframe, p.size, ray) {
            if best.is_none_or(|(_, bt)| t < bt) {
                best = Some((p.id, t));
            }
        }
    }
    for draw in &scene.skinned {
        if let Some(t) = hit_skin(draw, ray) {
            if best.is_none_or(|(_, bt)| t < bt) {
                best = Some((draw.id, t));
            }
        }
    }
    best
}

/// Two-sided triangle intersections in the same pose as the GPU draw.
pub fn hit_skin(draw: &crate::skinned::SkinnedDraw, ray: Ray) -> Option<f32> {
    let asset = &draw.asset;
    let (lo, hi) = asset.bounds(&draw.palette);
    slab(ray.origin - (lo + hi) / 2., ray.dir, (hi - lo) / 2.)?;
    let points: Vec<_> = asset
        .vertices
        .iter()
        .map(|v| {
            let mut point = Vec3::ZERO;
            for (j, w) in v.joints.to_array().into_iter().zip(v.weights.to_array()) {
                if w != 0. {
                    point += draw
                        .palette
                        .get(usize::from(j))?
                        .transform_point3(v.position)
                        * w;
                }
            }
            Some(point)
        })
        .collect::<Option<_>>()?;
    asset
        .indices
        .as_chunks::<{ crate::skinned::INDICES_PER_TRIANGLE }>()
        .0
        .iter()
        .filter_map(|idx| {
            let a = *points.get(idx[0] as usize)?;
            let ab = *points.get(idx[1] as usize)? - a;
            let ac = *points.get(idx[2] as usize)? - a;
            let h = ray.dir.cross(ac);
            let det = ab.dot(h);
            if det.abs() <= f32::EPSILON {
                return None;
            }
            let delta = ray.origin - a;
            let u = delta.dot(h) / det;
            let q = delta.cross(ab);
            let v = ray.dir.dot(q) / det;
            let t = ac.dot(q) / det;
            (u >= 0. && v >= 0. && u + v <= 1. && t >= 0.).then_some(t)
        })
        .min_by(f32::total_cmp)
}

/// Distance along `ray` to an oriented box, if it is hit.
pub fn hit(cframe: &CFrame, size: Vector3, ray: Ray) -> Option<f32> {
    let inv = cframe.inverse().to_affine();
    let o = inv.transform_point3(ray.origin);
    let d = inv.transform_vector3(ray.dir);
    slab(o, d, size.to_glam() * 0.5)
}

fn slab(o: Vec3, d: Vec3, half: Vec3) -> Option<f32> {
    let (mut t0, mut t1) = (0.0f32, f32::INFINITY);
    for i in 0..3 {
        if d[i].abs() < 1e-8 {
            if o[i].abs() > half[i] {
                return None;
            }
            continue;
        }
        let (a, b) = ((-half[i] - o[i]) / d[i], (half[i] - o[i]) / d[i]);
        t0 = t0.max(a.min(b));
        t1 = t1.min(a.max(b));
        if t0 > t1 {
            return None;
        }
    }
    Some(t0)
}

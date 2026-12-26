use crate::camera::Ray;
use crate::scene::Scene;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, InstanceId, Vector3};

/// Nearest part hit by `ray`, with distance. Uses each part's oriented bounding box.
pub fn pick(scene: &Scene, ray: Ray) -> Option<(InstanceId, f32)> {
    let mut best: Option<(InstanceId, f32)> = None;
    for p in scene.cpu_parts() {
        if let Some(t) = hit(&p.cframe, p.size, ray) {
            if best.is_none_or(|(_, bt)| t < bt) {
                best = Some((p.id, t));
            }
        }
    }
    best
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

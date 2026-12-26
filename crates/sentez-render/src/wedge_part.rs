//! `WedgePart`: the GPU wedge solid.

use sentez_types::glam::Vec3;

use crate::gpu::geometry::MeshData;

pub(crate) const WEDGE_CENTROID: Vec3 = Vec3::new(0.0, -1.0 / 6.0, 1.0 / 6.0);

/// Right-angled wedge: slope rises toward +Z, back face at +Z, like Studio's WedgePart.
pub fn wedge() -> MeshData {
    let mut m = MeshData::default();
    let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z) * 0.5;
    let (a, b, c, d, e, f) = (
        p(-1., -1., -1.),
        p(1., -1., -1.),
        p(1., -1., 1.),
        p(-1., -1., 1.),
        p(-1., 1., 1.),
        p(1., 1., 1.),
    );
    let inside = WEDGE_CENTROID;
    m.flat(&[a, b, c, d], inside);
    m.flat(&[d, c, f, e], inside);
    m.flat(&[a, b, f, e], inside);
    m.flat(&[a, d, e], inside);
    m.flat(&[b, c, f], inside);
    m
}

//! `WedgePart`: its convex collider, sloping up toward +Z.

use rapier3d::prelude::*;

/// Wedge filling the box with half extents `h`; a flat box falls back to a cuboid.
pub(crate) fn collider(h: Vector<Real>) -> SharedShape {
    let p = |x: f32, y: f32, z: f32| Point::new(x * h.x, y * h.y, z * h.z);
    let pts = [
        p(-1., -1., -1.),
        p(1., -1., -1.),
        p(1., -1., 1.),
        p(-1., -1., 1.),
        p(-1., 1., 1.),
        p(1., 1., 1.),
    ];
    SharedShape::convex_hull(&pts).unwrap_or_else(|| SharedShape::cuboid(h.x, h.y, h.z))
}

//! Collider shapes for each part kind. Axes follow the renderer: cylinders run along X,
//! wedges rise toward +Z.

use crate::part_state::{PartState, ShapeKind};
use crate::wedge_part;
use rapier3d::math::{Isometry, Real, Vector};
use rapier3d::prelude::*;
use std::f32::consts::FRAC_PI_2;

const MIN_EXTENT: f32 = 0.001;

pub fn half_extents(size: sentez_types::Vector3) -> Vector<Real> {
    Vector::new(
        (size.x.abs() * 0.5).max(MIN_EXTENT),
        (size.y.abs() * 0.5).max(MIN_EXTENT),
        (size.z.abs() * 0.5).max(MIN_EXTENT),
    )
}

/// Shape plus its offset inside the body frame.
pub fn build_shape(state: &PartState) -> (SharedShape, Isometry<Real>) {
    let h = half_extents(state.size);
    match state.shape {
        ShapeKind::Block => (SharedShape::cuboid(h.x, h.y, h.z), Isometry::identity()),
        ShapeKind::Ball => (
            SharedShape::ball(h.x.min(h.y).min(h.z)),
            Isometry::identity(),
        ),
        ShapeKind::Cylinder => (
            SharedShape::cylinder(h.x, h.y.min(h.z)),
            Isometry::rotation(Vector::z() * FRAC_PI_2),
        ),
        ShapeKind::Wedge => (wedge_part::collider(h), Isometry::identity()),
    }
}

pub fn build_collider(
    state: &PartState,
    hull: Option<crate::mesh_part::Hull>,
    user_data: u128,
    groups: InteractionGroups,
) -> ColliderBuilder {
    let builder = if let Some(hull) = hull {
        let mut props = hull.unit;
        props.set_mass(props.mass() * state.density, true);
        ColliderBuilder::new(hull.shape).mass_properties(props)
    } else {
        let (shape, offset) = build_shape(state);
        ColliderBuilder::new(shape)
            .position(offset)
            .density(state.density)
    };
    builder
        .friction(state.friction)
        .restitution(state.elasticity)
        .friction_combine_rule(CoefficientCombineRule::Average)
        .restitution_combine_rule(CoefficientCombineRule::Average)
        .sensor(!state.can_collide)
        .collision_groups(groups)
        .active_events(if state.can_touch {
            ActiveEvents::COLLISION_EVENTS
        } else {
            ActiveEvents::empty()
        })
        .active_hooks(ActiveHooks::FILTER_CONTACT_PAIRS)
        .user_data(user_data)
}

//! Spherical joint limits and angular impulses in attachment space.

use super::*;
use sentez_types::names as n;
use std::f32::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Socket {
    twist: Option<[Real; 2]>,
    cone: Option<Real>,
    torque: Real,
    restitution: Real,
}

impl Socket {
    pub(super) fn read(dm: &DataModel, id: InstanceId) -> Self {
        let value = |name| float_prop(dm, id, name, 0.0);
        let angle = |name| value(name).to_radians().clamp(-PI, PI);
        let twist = flag(dm, id, n::TwistLimitsEnabled).then(|| {
            let a = angle(n::TwistLowerAngle);
            let b = angle(n::TwistUpperAngle);
            [a.min(b), a.max(b)]
        });
        Self {
            twist,
            cone: flag(dm, id, n::LimitsEnabled).then(|| angle(n::UpperAngle).max(0.0)),
            torque: value(n::MaxFrictionTorque).max(0.0),
            restitution: value(n::Restitution).clamp(0.0, 1.0),
        }
    }

    pub(crate) fn active(self) -> bool {
        self.torque > 0.0
            || (self.restitution > 0.0 && (self.twist.is_some() || self.cone.is_some()))
    }

    pub(crate) fn apply(
        self,
        bodies: &mut RigidBodySet,
        pair: (RigidBodyHandle, RigidBodyHandle),
        first: Isometry<Real>,
        second: Isometry<Real>,
        dt: Real,
    ) {
        let (a, b) = pair;
        let relative = bodies[b].angvel() - bodies[a].angvel();
        if self.torque > 0.0 {
            if let Some(axis) = relative.try_normalize(Real::EPSILON) {
                impulse(bodies, pair, axis, -relative.norm(), self.torque * dt);
            }
        }
        if self.restitution <= 0.0 {
            return;
        }
        let x = first.rotation * Vector::x();
        let mut bounce = |axis: Vector<Real>, angle: Real, [lo, hi]: [Real; 2]| {
            let rate = axis.dot(&(bodies[b].angvel() - bodies[a].angvel()));
            let next = angle + rate * dt;
            if lo < hi && ((rate > 0.0 && next >= hi) || (rate < 0.0 && next <= lo)) {
                let change = -(1.0 + self.restitution) * rate;
                impulse(bodies, pair, axis, change, Real::MAX);
            }
        };
        if let Some(limits) = self.twist {
            let q = first.rotation.inverse() * second.rotation;
            let twist = 2.0 * q.i.atan2(q.w);
            bounce(x, twist.sin().atan2(twist.cos()), limits);
        }
        if let Some(limit) = self.cone.filter(|angle| *angle > 0.0 && *angle < PI) {
            let other = second.rotation * Vector::x();
            let cross = x.cross(&other);
            if let Some(axis) = cross.try_normalize(Real::EPSILON) {
                // Crossing the centre of the cone is unrestricted.
                bounce(axis, cross.norm().atan2(x.dot(&other)), [-PI, limit]);
            }
        }
    }
}

fn impulse(
    bodies: &mut RigidBodySet,
    (a, b): (RigidBodyHandle, RigidBodyHandle),
    axis: Vector<Real>,
    change: Real,
    cap: Real,
) {
    let response = |body: &RigidBody| {
        if body.is_dynamic() {
            (body.mass_properties().effective_world_inv_inertia_sqrt * axis).norm_squared()
        } else {
            0.0
        }
    };
    let inverse = response(&bodies[a]) + response(&bodies[b]);
    if inverse > 0.0 {
        let amount = (change / inverse).clamp(-cap, cap);
        if amount.is_finite() && amount.abs() > Real::EPSILON {
            bodies[a].apply_torque_impulse(-axis * amount, true);
            bodies[b].apply_torque_impulse(axis * amount, true);
        }
    }
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let socket = spec.socket.expect("missing socket parameters");
    let mut joint = GenericJointBuilder::new(JointAxesMask::LOCKED_SPHERICAL_AXES)
        .local_frame1(iso(spec.frame0))
        .local_frame2(iso(spec.frame1));
    if let Some(limits) = socket.twist {
        joint = joint.limits(JointAxis::AngX, limits);
    }
    let swing = JointAxesMask::ANG_Y | JointAxesMask::ANG_Z;
    if socket.cone == Some(0.0) {
        joint = joint.locked_axes(JointAxesMask::LOCKED_SPHERICAL_AXES | swing);
    } else if let Some(angle) = socket.cone.filter(|angle| *angle < PI) {
        // Rapier measures unsigned swing. A zero lower limit blocks one way out of the centre.
        joint = joint
            .coupled_axes(swing)
            .limits(JointAxis::AngY, [-PI, angle]);
    }
    joint.build()
}

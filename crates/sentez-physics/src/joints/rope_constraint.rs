//! `RopeConstraint`: maximum distance between two anchors.

use super::*;
use sentez_types::names as n;

#[cfg(test)]
mod tests;

pub(super) fn params(dm: &DataModel, id: InstanceId) -> Vec<f32> {
    let read = |key| float_prop(dm, id, key, 0.0).max(0.0);
    let length = read(n::Length);
    let bounce = read(n::Restitution).min(1.0);
    if flag(dm, id, n::WinchEnabled) {
        vec![
            length,
            bounce,
            read(n::WinchTarget).min(length),
            read(n::WinchSpeed),
            read(n::WinchForce),
            read(n::WinchResponsiveness),
        ]
    } else if bounce > 0.0 {
        vec![length, bounce]
    } else {
        vec![length]
    }
}

pub(crate) fn pull(p: &[f32], gap: f32, rate: f32, inv_mass: f32, dt: f32, cfg: &Config) -> f32 {
    let impact = if gap >= p[0] - cfg.rope_contact_slop && rate > 1.0 && p[1] > 0.0 {
        (1.0 + p[1]) * rate / inv_mass
    } else {
        0.0
    };
    let &[_, _, target, speed, force, response] = p else {
        return impact;
    };
    // Implicit damping keeps the winch stable at high responsiveness.
    let [min, max] = cfg.winch_response_range;
    let response = response.clamp(min, max);
    let k = (response / 2.0).powi(2);
    let desired = (rate - dt * k * (gap - target)) / (1.0 + dt * (response + dt * k));
    let tension = (rate - desired.clamp(-speed, speed)).max(0.0) / inv_mass;
    impact.max(tension.min(force * dt))
}

pub(super) fn build(spec: &JointSpec) -> GenericJoint {
    let p = &spec.params;
    RopeJointBuilder::new(p[0])
        .local_anchor1(anchor(spec.frame0))
        .local_anchor2(anchor(spec.frame1))
        .build()
        .into()
}

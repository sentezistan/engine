//! Query-only motion for upright capsules. The caller owns velocity and floor snapping.
use crate::{PhysicsWorld, QueryParams, RayHit};
use sentez_dom::DataModel;
use sentez_types::Vector3;

pub struct CapsuleMotor {
    pub width: f32,
    pub height: f32,
    /// Distance from the query origin to the support plane at rest.
    pub clearance: f32,
    pub skin: f32,
    pub snap: f32,
    pub step_height: f32,
    /// Cosine of the steepest walkable angle.
    pub min_normal_y: f32,
}

pub struct GroundMove {
    pub displacement: Vector3,
    pub floor: Option<RayHit>,
}

impl CapsuleMotor {
    /// Sweep a horizontal displacement, then probe for support including predicted descent.
    pub fn sweep(
        &self,
        world: &mut PhysicsWorld,
        dm: &mut DataModel,
        filter: &QueryParams,
        origin: Vector3,
        mut displacement: Vector3,
        descent: f32,
    ) -> GroundMove {
        let distance = displacement.magnitude();
        if distance > 0.0 {
            let wall = world.capsulecast(dm, origin, self.width, self.height, displacement, filter);
            if let Some(hit) = wall.filter(|hit| hit.normal.y < self.min_normal_y) {
                let travel = (hit.distance - self.skin).clamp(0.0, distance);
                displacement = displacement * (travel / distance);
            }
        }
        let down = -Vector3::Y_AXIS;
        let mut support = |at, depth: f32| world.raycast(dm, at, down * depth, filter);
        let reach = self.clearance + self.snap;
        let mut floor = support(origin + displacement, reach + descent.max(0.0));
        if floor.is_some_and(|hit| {
            hit.normal.y < self.min_normal_y || self.clearance - hit.distance > self.step_height
        }) {
            displacement = Vector3::ZERO;
            floor = support(origin, reach).filter(|hit| hit.normal.y >= self.min_normal_y);
        }
        GroundMove {
            displacement,
            floor,
        }
    }
}

#[cfg(test)]
mod tests;

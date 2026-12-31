use super::*;
use crate::default_params;
use sentez_types::{names as n, CFrame, InstanceId, Variant};

fn block(dm: &mut DataModel, center: Vector3, size: Vector3) -> InstanceId {
    let ws = dm.get_service(n::Workspace).unwrap();
    let part = dm.create(n::Part).unwrap();
    let frame = CFrame::from_position(center);
    dm.set_property(part, n::CFrame, Variant::CFrame(frame))
        .unwrap();
    dm.set_property(part, n::Size, Variant::Vector3(size))
        .unwrap();
    dm.set_property(part, n::Anchored, Variant::Bool(true))
        .unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    part
}

fn motor() -> CapsuleMotor {
    CapsuleMotor {
        width: 1.0,
        height: 2.0,
        clearance: 2.0,
        skin: 0.1,
        snap: 0.05,
        step_height: 0.25,
        min_normal_y: 0.7,
    }
}

#[test]
fn step_limit_controls_displacement_and_support_without_a_rig() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut world = PhysicsWorld::new();
    let filter = default_params(&world);
    let floor = block(&mut dm, Vector3::ZERO, Vector3::new(20., 2., 20.));
    let step = block(&mut dm, Vector3::new(3., 1., 0.), Vector3::new(2., 1., 2.));
    let origin = Vector3::new(0., 3., 0.);
    let delta = Vector3::new(3., 0., 0.);
    let mut body = motor();
    let blocked = body.sweep(&mut world, &mut dm, &filter, origin, delta, 0.);
    assert_eq!(blocked.displacement, Vector3::ZERO);
    assert_eq!(blocked.floor.unwrap().part, floor);
    body.step_height = 0.6;
    let allowed = body.sweep(&mut world, &mut dm, &filter, origin, delta, 0.);
    assert_eq!(allowed.displacement, delta);
    assert_eq!(allowed.floor.unwrap().part, step);
}

#[test]
fn predicted_descent_extends_the_probe_without_moving_the_body() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut world = PhysicsWorld::new();
    let filter = default_params(&world);
    let floor = block(&mut dm, Vector3::ZERO, Vector3::new(10., 2., 10.));
    let origin = Vector3::new(0., 4., 0.);
    let mut probe = |fall| motor().sweep(&mut world, &mut dm, &filter, origin, Vector3::ZERO, fall);
    assert!(probe(0.).floor.is_none());
    let hit = probe(1.5);
    assert_eq!(hit.floor.unwrap().part, floor);
    assert_eq!(hit.displacement, Vector3::ZERO);
}

#[test]
fn capsule_stops_short_of_wall_by_skin_width() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut world = PhysicsWorld::new();
    let filter = default_params(&world);
    block(&mut dm, Vector3::new(4., 0., 0.), Vector3::new(2., 8., 8.));
    let delta = Vector3::new(6., 0., 0.);
    let result = motor().sweep(&mut world, &mut dm, &filter, Vector3::ZERO, delta, 0.);
    assert!((result.displacement.x - 2.4).abs() < 0.001);
    assert!(result.floor.is_none());
}

//! Ignored timing probes: `cargo test -p sentez-physics --release --test query_perf -- --ignored --nocapture`.

use sentez_dom::DataModel;
use sentez_physics::{default_params, PhysicsWorld};
use sentez_types::{CFrame, Variant, Vector3};
use std::time::Instant;

const PARTS: usize = 10_000;
const REPEATS: usize = 100;
const SIDE: usize = 22;

fn scene() -> DataModel {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    for i in 0..PARTS {
        let p = dm.create("Part").unwrap();
        let at = Vector3::new(
            (i % SIDE) as f32 * 4.0,
            ((i / SIDE) % SIDE) as f32 * 4.0,
            (i / (SIDE * SIDE)) as f32 * 4.0,
        );
        dm.set_property(p, "CFrame", Variant::CFrame(CFrame::from_position(at)))
            .unwrap();
        dm.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
    }
    dm
}

#[test]
#[ignore]
fn ray_queries_on_ten_thousand_parts() {
    let mut dm = scene();
    let mut world = PhysicsWorld::new();
    let params = default_params(&world);
    let origin = Vector3::new(-10.0, 0.0, 0.0);
    let dir = Vector3::new(500.0, 0.0, 0.0);
    let first = Instant::now();
    let hit = world.raycast(&mut dm, origin, dir, &params);
    let first_ms = first.elapsed().as_secs_f64() * 1000.0;
    assert!(hit.is_some());
    let t = Instant::now();
    for _ in 0..REPEATS {
        assert!(world.raycast(&mut dm, origin, dir, &params).is_some());
    }
    let rest_ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("first_query_ms={first_ms:.3} repeat_{REPEATS}_total_ms={rest_ms:.3}");
}

#[test]
#[ignore]
fn ray_queries_with_one_part_moved_before_each() {
    let mut dm = scene();
    let mut world = PhysicsWorld::new();
    let params = default_params(&world);
    let origin = Vector3::new(-10.0, 0.0, 0.0);
    let dir = Vector3::new(500.0, 0.0, 0.0);
    let ws = dm.get_service("Workspace").unwrap();
    let mover = dm.children(ws)[PARTS / 2];
    assert!(world.raycast(&mut dm, origin, dir, &params).is_some());
    let t = Instant::now();
    for i in 0..REPEATS {
        let at = Vector3::new(1000.0 + i as f32, 0.0, 0.0);
        dm.set_property(mover, "CFrame", Variant::CFrame(CFrame::from_position(at)))
            .unwrap();
        assert!(world.raycast(&mut dm, origin, dir, &params).is_some());
    }
    let total_ms = t.elapsed().as_secs_f64() * 1000.0;
    println!("moved_repeat_{REPEATS}_total_ms={total_ms:.3}");
}

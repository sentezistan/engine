//! Queries skip the Workspace walk while the DataModel is unchanged; every kind of edit made
//! right before a query must still be seen, and a fresh world must agree with the cached one.

use sentez_dom::DataModel;
use sentez_physics::{default_params, PhysicsWorld, QueryParams};
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

const ORIGIN: Vector3 = Vector3::new(-10.0, 0.0, 0.0);
const AIM: Vector3 = Vector3::new(100.0, 0.0, 0.0);
const SPACING: f32 = 10.0;
const EDGE: f32 = 4.0;
const EPS: f32 = 0.01;

fn at(x: f32, y: f32) -> Variant {
    Variant::CFrame(CFrame::from_position(Vector3::new(x, y, 0.0)))
}

fn make(dm: &mut DataModel, x: f32, anchored: bool) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(p, "Size", Variant::Vector3(Vector3::new(EDGE, EDGE, EDGE)))
        .unwrap();
    dm.set_property(p, "CFrame", at(x, 0.0)).unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(anchored))
        .unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    p
}

fn link(dm: &mut DataModel, class: &str, a: InstanceId, b: InstanceId) -> InstanceId {
    let ws = dm.get_service("Workspace").unwrap();
    let j = dm.create(class).unwrap();
    dm.set_property(j, "Part0", Variant::Ref(Some(a))).unwrap();
    dm.set_property(j, "Part1", Variant::Ref(Some(b))).unwrap();
    dm.set_parent(j, Some(ws)).unwrap();
    j
}

fn set(dm: &mut DataModel, id: InstanceId, name: &str, v: Variant) {
    dm.set_property(id, name, v).unwrap();
}

struct Rig {
    dm: DataModel,
    world: PhysicsWorld,
    params: QueryParams,
    a: InstanceId,
    b: InstanceId,
    c: InstanceId,
}

#[test]
fn parallel_joint_index_survives_retargeting_and_removal() {
    let mut r = rig();
    let weld = link(&mut r.dm, "WeldConstraint", r.a, r.b);
    let other = link(&mut r.dm, "WeldConstraint", r.a, r.b);
    r.world.sync(&mut r.dm);
    assert_eq!(r.world.joints_of(r.b).len(), 2);
    assert_eq!(r.world.connected_parts(r.a, false), vec![r.b]);
    set(&mut r.dm, weld, "Part1", Variant::Ref(Some(r.c)));
    r.agrees_with_fresh();
    assert_eq!(r.world.joints_of(r.c).len(), 1);
    r.dm.destroy(other);
    r.agrees_with_fresh();
    assert!(r.world.joints_of(r.b).is_empty());
    assert_eq!(r.world.connected_parts(r.a, true), vec![r.c]);
}

fn rig() -> Rig {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let a = make(&mut dm, 0.0, true);
    let b = make(&mut dm, SPACING, true);
    let c = make(&mut dm, SPACING * 2.0, true);
    let world = PhysicsWorld::new();
    let params = default_params(&world);
    Rig {
        dm,
        world,
        params,
        a,
        b,
        c,
    }
}

impl Rig {
    fn ray(&mut self) -> Option<(InstanceId, f32)> {
        self.world
            .raycast(&mut self.dm, ORIGIN, AIM, &self.params)
            .map(|h| (h.part, h.distance))
    }

    fn first(&mut self) -> Option<InstanceId> {
        self.ray().map(|h| h.0)
    }

    fn fresh_ray(&mut self) -> Option<(InstanceId, f32)> {
        let mut other = PhysicsWorld::new();
        other
            .raycast(&mut self.dm, ORIGIN, AIM, &self.params)
            .map(|h| (h.part, h.distance))
    }

    fn agrees_with_fresh(&mut self) {
        assert_eq!(self.ray(), self.fresh_ray());
        let mut other = PhysicsWorld::new();
        other.sync(&mut self.dm);
        self.world.sync(&mut self.dm);
        assert_eq!(self.world.tracked_parts(), other.tracked_parts());
        let ids = [self.a, self.b, self.c];
        for id in ids {
            assert_eq!(self.world.mass(id), other.mass(id));
            assert_eq!(self.world.joints_of(id), other.joints_of(id));
            for jd in ids {
                assert_eq!(
                    self.world.can_collide_with(id, jd),
                    other.can_collide_with(id, jd)
                );
            }
        }
    }
}

#[test]
fn a_part_moved_right_before_the_query_is_seen() {
    let mut r = rig();
    assert_eq!(r.first(), Some(r.a));
    set(&mut r.dm, r.a, "CFrame", at(0.0, 50.0));
    assert_eq!(r.first(), Some(r.b));
    r.agrees_with_fresh();
}

#[test]
fn a_resized_part_is_seen() {
    let mut r = rig();
    let (_, before) = r.ray().unwrap();
    set(
        &mut r.dm,
        r.a,
        "Size",
        Variant::Vector3(Vector3::new(EDGE * 2.0, EDGE, EDGE)),
    );
    let (id, after) = r.ray().unwrap();
    assert_eq!(id, r.a);
    assert!((before - after - EDGE / 2.0).abs() < EPS);
    r.agrees_with_fresh();
}

#[test]
fn an_added_part_is_seen() {
    let mut r = rig();
    assert_eq!(r.first(), Some(r.a));
    let d = make(&mut r.dm, -SPACING / 2.0, true);
    assert_eq!(r.first(), Some(d));
    r.agrees_with_fresh();
}

#[test]
fn a_deleted_part_is_gone() {
    let mut r = rig();
    assert_eq!(r.first(), Some(r.a));
    r.dm.destroy(r.a);
    assert_eq!(r.first(), Some(r.b));
    assert_eq!(r.world.tracked_parts(), 2);
    r.agrees_with_fresh();
}

#[test]
fn a_part_taken_out_of_and_returned_to_the_workspace() {
    let mut r = rig();
    let ws = r.dm.get_service("Workspace").unwrap();
    assert_eq!(r.first(), Some(r.a));
    r.dm.set_parent(r.a, None).unwrap();
    assert_eq!(r.first(), Some(r.b));
    assert_eq!(r.world.tracked_parts(), 2);
    r.agrees_with_fresh();
    r.dm.set_parent(r.a, Some(ws)).unwrap();
    assert_eq!(r.first(), Some(r.a));
    r.agrees_with_fresh();
}

#[test]
fn can_query_is_honoured_and_undone() {
    let mut r = rig();
    assert_eq!(r.first(), Some(r.a));
    set(&mut r.dm, r.a, "CanQuery", Variant::Bool(false));
    assert_eq!(r.first(), Some(r.b));
    r.agrees_with_fresh();
    set(&mut r.dm, r.a, "CanQuery", Variant::Bool(true));
    assert_eq!(r.first(), Some(r.a));
    r.agrees_with_fresh();
}

#[test]
fn can_collide_is_honoured_and_undone() {
    let mut r = rig();
    r.params.respect_can_collide = true;
    assert_eq!(r.first(), Some(r.a));
    set(&mut r.dm, r.a, "CanCollide", Variant::Bool(false));
    assert_eq!(r.first(), Some(r.b));
    assert!(!r.world.can_collide_with(r.a, r.b));
    r.agrees_with_fresh();
    set(&mut r.dm, r.a, "CanCollide", Variant::Bool(true));
    assert_eq!(r.first(), Some(r.a));
    assert!(r.world.can_collide_with(r.a, r.b));
    r.agrees_with_fresh();
}

#[test]
fn massless_changes_are_seen_and_undone() {
    let mut r = rig();
    set(
        &mut r.dm,
        r.b,
        "Size",
        Variant::Vector3(Vector3::new(2.3, 3.7, 4.1)),
    );
    set(&mut r.dm, r.a, "Anchored", Variant::Bool(false));
    set(&mut r.dm, r.b, "Anchored", Variant::Bool(false));
    link(&mut r.dm, "WeldConstraint", r.a, r.b);
    r.world.sync(&mut r.dm);
    let full = r.world.mass(r.b).unwrap();
    assert!(full > EPS);
    set(&mut r.dm, r.b, "Massless", Variant::Bool(true));
    r.world.sync(&mut r.dm);
    assert!(r.world.mass(r.b).unwrap() < EPS / 10.0);
    r.agrees_with_fresh();
    set(&mut r.dm, r.b, "Massless", Variant::Bool(false));
    r.world.sync(&mut r.dm);
    assert_eq!(r.world.mass(r.b), Some(full));
    r.agrees_with_fresh();
}

#[test]
fn joints_added_changed_and_removed_are_seen() {
    let mut r = rig();
    r.world.sync(&mut r.dm);
    assert!(r.world.joints_of(r.a).is_empty());
    let j = link(&mut r.dm, "WeldConstraint", r.a, r.b);
    r.world.sync(&mut r.dm);
    assert_eq!(r.world.joints_of(r.a).len(), 1);
    r.agrees_with_fresh();
    set(&mut r.dm, j, "Part1", Variant::Ref(Some(r.c)));
    r.world.sync(&mut r.dm);
    assert!(r.world.joints_of(r.b).is_empty());
    assert_eq!(r.world.joints_of(r.c).len(), 1);
    r.agrees_with_fresh();
    r.dm.destroy(j);
    r.world.sync(&mut r.dm);
    assert!(r.world.joints_of(r.a).is_empty());
    r.agrees_with_fresh();
}

#[test]
fn no_collision_constraints_are_seen_toggled_and_removed() {
    let mut r = rig();
    r.world.sync(&mut r.dm);
    assert!(r.world.can_collide_with(r.a, r.b));
    let n = link(&mut r.dm, "NoCollisionConstraint", r.a, r.b);
    r.world.sync(&mut r.dm);
    assert!(!r.world.can_collide_with(r.a, r.b));
    r.agrees_with_fresh();
    set(&mut r.dm, n, "Enabled", Variant::Bool(false));
    r.world.sync(&mut r.dm);
    assert!(r.world.can_collide_with(r.a, r.b));
    r.agrees_with_fresh();
    set(&mut r.dm, n, "Enabled", Variant::Bool(true));
    r.world.sync(&mut r.dm);
    assert!(!r.world.can_collide_with(r.a, r.b));
    r.dm.destroy(n);
    r.world.sync(&mut r.dm);
    assert!(r.world.can_collide_with(r.a, r.b));
    r.agrees_with_fresh();
}

#[test]
fn restoring_old_values_restores_the_old_answer() {
    let mut r = rig();
    let original = r.ray();
    let home = r.dm.property(r.a, "CFrame").unwrap();
    set(&mut r.dm, r.a, "CFrame", at(0.0, 50.0));
    assert_ne!(r.ray(), original);
    set(&mut r.dm, r.a, "CFrame", home);
    assert_eq!(r.ray(), original);
    r.agrees_with_fresh();
}

#[test]
fn a_rebuilt_model_gets_a_fresh_answer_from_a_new_world() {
    let mut r = rig();
    assert_eq!(r.first(), Some(r.a));
    let mut copy = r.dm.clone();
    set(&mut copy, r.a, "CFrame", at(0.0, 50.0));
    let mut restarted = PhysicsWorld::new();
    let hit = restarted
        .raycast(&mut copy, ORIGIN, AIM, &r.params)
        .map(|h| h.part);
    assert_eq!(hit, Some(r.b));
    assert_eq!(r.first(), Some(r.a));
}

#[test]
fn a_part_that_fell_out_of_the_world_is_not_hit_afterwards() {
    let mut r = rig();
    let faller = make(&mut r.dm, -SPACING / 2.0, false);
    set(&mut r.dm, faller, "CFrame", at(-SPACING / 2.0, -499.9));
    assert_eq!(r.first(), Some(r.a));
    assert_eq!(r.world.tracked_parts(), 4);
    for _ in 0..600 {
        r.world.step(&mut r.dm, 1.0 / 60.0);
        if r.dm.property(faller, "Name").is_none() {
            break;
        }
    }
    assert_eq!(r.first(), Some(r.a));
    assert_eq!(r.world.tracked_parts(), 3);
}

#[test]
fn snapping_a_weld_settles_and_stops_resyncing() {
    let mut r = rig();
    set(&mut r.dm, r.b, "Anchored", Variant::Bool(false));
    link(&mut r.dm, "Weld", r.a, r.b);
    r.world.sync(&mut r.dm);
    r.world.sync(&mut r.dm);
    let settled = r.dm.revision();
    r.world.sync(&mut r.dm);
    assert_eq!(r.dm.revision(), settled);
    r.agrees_with_fresh();
}

#[test]
fn a_collision_group_change_reaches_the_next_query() {
    let mut r = rig();
    r.world.groups.register("Ghost").unwrap();
    set(
        &mut r.dm,
        r.a,
        "CollisionGroup",
        Variant::String("Ghost".into()),
    );
    assert_eq!(r.first(), Some(r.a));
    r.world
        .groups
        .set_collidable("Default", "Ghost", false)
        .unwrap();
    assert_eq!(r.first(), Some(r.b));
    r.world
        .groups
        .set_collidable("Default", "Ghost", true)
        .unwrap();
    assert_eq!(r.first(), Some(r.a));
}

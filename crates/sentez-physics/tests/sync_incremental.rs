//! `sync` re-reads only Parts whose properties were set, and falls back to the full walk for
//! everything it cannot vouch for. Every case also compares against a world built from scratch.

use sentez_dom::DataModel;
use sentez_physics::{default_params, PhysicsWorld};
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

const COUNT: usize = 12;

fn at(x: f32) -> Variant {
    Variant::CFrame(CFrame::from_position(Vector3::new(x, 0.0, 0.0)))
}

fn scene() -> (DataModel, Vec<InstanceId>) {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let ids = (0..COUNT)
        .map(|i| {
            let p = dm.create("Part").unwrap();
            dm.set_property(p, "CFrame", at(i as f32 * 10.0)).unwrap();
            dm.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
            dm.set_parent(p, Some(ws)).unwrap();
            p
        })
        .collect();
    (dm, ids)
}

fn probe(world: &mut PhysicsWorld, dm: &mut DataModel) -> Vec<Option<(InstanceId, u32)>> {
    let params = default_params(world);
    [-3.0, -1.0, 0.0, 1.0, 3.0]
        .iter()
        .map(|y| {
            world
                .raycast(
                    dm,
                    Vector3::new(-50.0, *y, 0.0),
                    Vector3::new(500.0, 0.0, 0.0),
                    &params,
                )
                .map(|h| (h.part, h.distance.to_bits()))
        })
        .collect()
}

fn agrees_with_fresh(world: &mut PhysicsWorld, dm: &mut DataModel) {
    let got = probe(world, dm);
    let want = probe(&mut PhysicsWorld::new(), dm);
    assert_eq!(got, want);
}

fn primed() -> (DataModel, Vec<InstanceId>, PhysicsWorld) {
    let (mut dm, ids) = scene();
    let mut world = PhysicsWorld::new();
    agrees_with_fresh(&mut world, &mut dm);
    (dm, ids, world)
}

fn edits_stay_incremental(edit: impl Fn(&mut DataModel, &[InstanceId])) {
    let (mut dm, ids, mut world) = primed();
    let walks = world.full_walks();
    edit(&mut dm, &ids);
    agrees_with_fresh(&mut world, &mut dm);
    assert_eq!(world.full_walks(), walks, "an edit walked the Workspace");
}

fn edits_walk(edit: impl Fn(&mut DataModel, &[InstanceId])) {
    let (mut dm, ids, mut world) = primed();
    let walks = world.full_walks();
    edit(&mut dm, &ids);
    agrees_with_fresh(&mut world, &mut dm);
    assert!(
        world.full_walks() > walks,
        "a structural edit skipped the walk"
    );
}

#[test]
fn moving_one_part_updates_only_that_part() {
    edits_stay_incremental(|dm, ids| {
        dm.set_property(ids[3], "CFrame", at(5000.0)).unwrap();
    });
}

#[test]
fn resizing_hiding_and_unanchoring_are_picked_up_without_a_walk() {
    edits_stay_incremental(|dm, ids| {
        dm.set_property(
            ids[0],
            "Size",
            Variant::Vector3(Vector3::new(40.0, 40.0, 40.0)),
        )
        .unwrap();
        dm.set_property(ids[1], "CanQuery", Variant::Bool(false))
            .unwrap();
        dm.set_property(ids[2], "Anchored", Variant::Bool(false))
            .unwrap();
    });
}

#[test]
fn many_edits_to_one_part_between_queries_land_in_order() {
    edits_stay_incremental(|dm, ids| {
        for i in 0..50 {
            dm.set_property(ids[4], "CFrame", at(i as f32)).unwrap();
        }
    });
}

#[test]
fn changes_to_other_instances_and_loose_parts_do_not_force_a_walk() {
    edits_stay_incremental(|dm, ids| {
        let ws = dm.get_service("Workspace").unwrap();
        dm.set_property(ws, "Gravity", Variant::Float(50.0))
            .unwrap();
        let _ = ids;
    });
    let (mut dm, _, mut world) = primed();
    let loose = dm.create("Part").unwrap();
    let storage = dm.get_service("ReplicatedStorage").unwrap();
    dm.set_parent(loose, Some(storage)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    let walks = world.full_walks();
    dm.set_property(loose, "CFrame", at(1.0)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    assert_eq!(world.full_walks(), walks);
}

#[test]
fn reparenting_out_of_the_workspace_stays_incremental() {
    edits_stay_incremental(|dm, ids| {
        dm.set_parent(ids[0], None).unwrap();
    });
}

#[test]
fn destroying_a_part_stays_incremental() {
    edits_stay_incremental(|dm, ids| dm.destroy(ids[1]));
}

#[test]
fn adding_a_part_stays_incremental() {
    edits_stay_incremental(|dm, _| {
        let ws = dm.get_service("Workspace").unwrap();
        let p = dm.create("Part").unwrap();
        dm.set_property(p, "CFrame", at(-20.0)).unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
    });
}

#[test]
fn moving_a_part_into_a_model_stays_incremental() {
    edits_stay_incremental(|dm, ids| {
        let ws = dm.get_service("Workspace").unwrap();
        let m = dm.create("Model").unwrap();
        dm.set_parent(m, Some(ws)).unwrap();
        dm.set_parent(ids[2], Some(m)).unwrap();
    });
}

#[test]
fn a_model_with_parts_leaving_and_returning_stays_incremental() {
    edits_stay_incremental(|dm, ids| {
        let ws = dm.get_service("Workspace").unwrap();
        let m = dm.create("Model").unwrap();
        dm.set_parent(m, Some(ws)).unwrap();
        dm.set_parent(ids[0], Some(m)).unwrap();
        dm.set_parent(ids[1], Some(m)).unwrap();
        dm.set_parent(m, None).unwrap();
        dm.set_parent(ids[1], Some(ws)).unwrap();
        dm.destroy(m);
    });
}

#[test]
fn attributes_tags_and_place_metadata_walk() {
    edits_walk(|dm, ids| {
        dm.set_attribute(ids[0], "A", Some(Variant::Float(1.0)));
    });
    edits_walk(|dm, _| dm.set_metadata("k", Some("v".into())));
}

#[test]
fn a_part_whose_collision_group_changes_still_follows_the_group_table() {
    let (mut dm, ids, mut world) = primed();
    dm.set_property(ids[0], "CollisionGroup", Variant::String("Other".into()))
        .unwrap();
    agrees_with_fresh(&mut world, &mut dm);
}

#[test]
fn joints_only_force_the_full_walk_for_related_part_edits() {
    let (mut dm, ids, mut world) = primed();
    let ws = dm.get_service("Workspace").unwrap();
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(ids[0])))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(ids[1])))
        .unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    let walks = world.full_walks();
    dm.set_property(ids[2], "CFrame", at(17.0)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    assert_eq!(world.full_walks(), walks);
    dm.set_property(ids[0], "CFrame", at(7.0)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    assert!(world.full_walks() > walks);
}

#[test]
fn enabling_a_joint_by_property_walks() {
    let (mut dm, ids, mut world) = primed();
    let ws = dm.get_service("Workspace").unwrap();
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(ids[0])))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(ids[1])))
        .unwrap();
    dm.set_property(weld, "Enabled", Variant::Bool(false))
        .unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    let walks = world.full_walks();
    dm.set_property(weld, "Enabled", Variant::Bool(true))
        .unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    assert!(world.full_walks() > walks);
}

#[test]
fn a_journal_overflow_falls_back_to_the_walk() {
    let (mut dm, ids, mut world) = primed();
    let walks = world.full_walks();
    for i in 0..COUNT * 40 {
        dm.set_property(ids[i % COUNT], "CFrame", at(i as f32))
            .unwrap();
    }
    agrees_with_fresh(&mut world, &mut dm);
    assert!(world.full_walks() > walks);
}

#[test]
fn swapping_in_an_older_copy_of_the_model_walks() {
    let (mut dm, ids, mut world) = primed();
    let snapshot = dm.clone();
    dm.set_property(ids[0], "CFrame", at(900.0)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    let walks = world.full_walks();
    dm = snapshot;
    agrees_with_fresh(&mut world, &mut dm);
    assert!(world.full_walks() > walks);
}

#[test]
fn a_clone_edited_after_the_sync_point_is_followed_incrementally() {
    let (dm, ids, mut world) = primed();
    let mut copy = dm.clone();
    let walks = world.full_walks();
    copy.set_property(ids[5], "CFrame", at(-300.0)).unwrap();
    agrees_with_fresh(&mut world, &mut copy);
    assert_eq!(world.full_walks(), walks);
}

#[test]
fn a_different_model_with_the_same_shape_walks() {
    let (_, _, mut world) = primed();
    let (mut other, ids) = scene();
    other.set_property(ids[0], "CFrame", at(77.0)).unwrap();
    agrees_with_fresh(&mut world, &mut other);
}

#[test]
fn stepping_dynamic_parts_and_moving_a_static_one_agree_with_a_full_walk() {
    let (mut dm, ids) = scene();
    let ws = dm.get_service("Workspace").unwrap();
    let faller = dm.create("Part").unwrap();
    dm.set_property(faller, "CFrame", at(-100.0)).unwrap();
    dm.set_parent(faller, Some(ws)).unwrap();
    let mut world = PhysicsWorld::new();
    let mut twin_dm = dm.clone();
    let mut twin = PhysicsWorld::new();
    for frame in 0..30 {
        if frame % 3 == 0 {
            let x = frame as f32 * 4.0;
            dm.set_property(ids[1], "CFrame", at(x)).unwrap();
            twin_dm.set_property(ids[1], "CFrame", at(x)).unwrap();
        }
        world.step(&mut dm, 1.0 / 60.0);
        twin.step(&mut twin_dm, 1.0 / 60.0);
    }
    assert_eq!(probe(&mut world, &mut dm), probe(&mut twin, &mut twin_dm));
    assert_eq!(
        dm.property(faller, "CFrame").unwrap(),
        twin_dm.property(faller, "CFrame").unwrap()
    );
}

#[test]
fn a_declined_incremental_sync_keeps_the_moves_it_already_read() {
    let (mut dm, ids, mut world) = primed();
    let ws = dm.get_service("Workspace").unwrap();
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(ids[2])))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(ids[3])))
        .unwrap();
    dm.set_property(weld, "Enabled", Variant::Bool(false))
        .unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    agrees_with_fresh(&mut world, &mut dm);
    dm.set_property(ids[0], "CFrame", at(-35.0)).unwrap();
    dm.set_property(weld, "Enabled", Variant::Bool(true))
        .unwrap();
    agrees_with_fresh(&mut world, &mut dm);
}

#[test]
fn bulk_spawn_and_detach_keep_unwelded_mass_and_queries_current() {
    let (mut dm, _, mut world) = primed();
    let ws = dm.find_service("Workspace").unwrap();
    let group = dm.create("Folder").unwrap();
    dm.set_parent(group, Some(ws)).unwrap();
    for i in 0..256 {
        let id = dm.create("Part").unwrap();
        dm.set_property(id, "CFrame", at(-20.0 - i as f32)).unwrap();
        dm.set_property(id, "Massless", Variant::Bool(true))
            .unwrap();
        dm.set_parent(id, Some(group)).unwrap();
    }
    world.sync(&mut dm);
    agrees_with_fresh(&mut world, &mut dm);
    // The spawn may outrun the change journal and rescan; the detach must not.
    let walks = world.full_walks();
    dm.set_parent(group, None).unwrap();
    world.sync(&mut dm);
    agrees_with_fresh(&mut world, &mut dm);
    assert_eq!(world.full_walks(), walks);
}

#[test]
fn spawned_bodies_are_queryable_after_several_steps_without_queries() {
    let (mut dm, ids, mut world) = primed();
    let ws = dm.get_service("Workspace").unwrap();
    let weld = dm.create("WeldConstraint").unwrap();
    dm.set_property(weld, "Part0", Variant::Ref(Some(ids[0])))
        .unwrap();
    dm.set_property(weld, "Part1", Variant::Ref(Some(ids[1])))
        .unwrap();
    dm.set_parent(weld, Some(ws)).unwrap();
    world.sync(&mut dm);
    let walks = world.full_walks();
    for i in 0..24 {
        let part = dm.create("Part").unwrap();
        dm.set_property(part, "CFrame", at(150.)).unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        world.step(&mut dm, 1. / 60.);
        assert!(world.tracked_parts() > COUNT + i);
        assert_eq!(world.full_walks(), walks);
    }
    agrees_with_fresh(&mut world, &mut dm);
}

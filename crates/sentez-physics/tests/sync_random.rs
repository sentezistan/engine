//! A world kept in sync incrementally must answer exactly like a world built from scratch, whatever
//! mix of property edits, resizes, additions, deletions, reparenting, joints, undo and redo came before.

use sentez_dom::{DataModel, History, Op};
use sentez_physics::{default_params, PhysicsWorld};
use sentez_types::{CFrame, InstanceId, Variant, Vector3};

const SEEDS: u64 = 40;
const STEPS: usize = 90;
const START_PARTS: usize = 8;
const SPREAD: f32 = 140.0;
const SIZE_RANGE: f32 = 6.0;
const FLAGS: [&str; 4] = ["Anchored", "CanCollide", "CanQuery", "Massless"];

struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }

    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }

    fn pick(&mut self, items: &[InstanceId]) -> Option<InstanceId> {
        (!items.is_empty()).then(|| items[self.below(items.len())])
    }
}

struct Scene {
    dm: DataModel,
    history: History,
    ws: InstanceId,
    model: InstanceId,
    parts: Vec<InstanceId>,
    welds: Vec<InstanceId>,
    destroyed: Vec<InstanceId>,
    rng: Rng,
}

impl Scene {
    fn new(seed: u64) -> Self {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.get_service("Workspace").unwrap();
        let model = dm.create("Model").unwrap();
        dm.set_parent(model, Some(ws)).unwrap();
        let mut scene = Self {
            dm,
            history: History::default(),
            ws,
            model,
            parts: Vec::new(),
            welds: Vec::new(),
            destroyed: Vec::new(),
            rng: Rng(seed),
        };
        for _ in 0..START_PARTS {
            scene.add_part();
        }
        scene
    }

    fn alive(&self, id: InstanceId) -> bool {
        !self.destroyed.contains(&id)
    }

    fn live_parts(&self) -> Vec<InstanceId> {
        self.parts
            .iter()
            .copied()
            .filter(|p| self.alive(*p))
            .collect()
    }

    fn random_cframe(&mut self) -> Variant {
        let at = |r: &mut Rng, span: f32| (r.unit() - 0.25) * span;
        Variant::CFrame(CFrame::from_position(Vector3::new(
            at(&mut self.rng, SPREAD),
            at(&mut self.rng, SIZE_RANGE),
            at(&mut self.rng, SIZE_RANGE),
        )))
    }

    fn random_size(&mut self) -> Variant {
        let side = |r: &mut Rng| 0.5 + r.unit() * SIZE_RANGE;
        Variant::Vector3(Vector3::new(
            side(&mut self.rng),
            side(&mut self.rng),
            side(&mut self.rng),
        ))
    }

    fn record_set(&mut self, id: InstanceId, name: &str, value: Variant) {
        let old = self.dm.property(id, name);
        self.dm.set_property(id, name, value.clone()).unwrap();
        self.history.commit(
            "set",
            vec![Op::SetProperty {
                id,
                name: name.into(),
                old,
                new: value,
            }],
        );
    }

    fn record_parent(&mut self, id: InstanceId, new: Option<InstanceId>) {
        let old = self.dm.parent(id);
        let old_index = old.and_then(|p| self.dm.children(p).iter().position(|c| *c == id));
        self.dm.set_parent(id, new).unwrap();
        self.history.commit(
            "parent",
            vec![Op::SetParent {
                id,
                old,
                old_index,
                new,
            }],
        );
    }

    fn add_part(&mut self) {
        let p = self.dm.create("Part").unwrap();
        let cf = self.random_cframe();
        let size = self.random_size();
        self.dm.set_property(p, "CFrame", cf).unwrap();
        self.dm.set_property(p, "Size", size).unwrap();
        let anchored = self.rng.below(2) == 0;
        self.dm
            .set_property(p, "Anchored", Variant::Bool(anchored))
            .unwrap();
        self.parts.push(p);
        self.record_parent(p, Some(self.ws));
    }

    fn add_weld(&mut self) {
        let live = self.live_parts();
        let (Some(a), Some(b)) = (self.rng.pick(&live), self.rng.pick(&live)) else {
            return;
        };
        let weld = self.dm.create("WeldConstraint").unwrap();
        self.dm
            .set_property(weld, "Part0", Variant::Ref(Some(a)))
            .unwrap();
        self.dm
            .set_property(weld, "Part1", Variant::Ref(Some(b)))
            .unwrap();
        self.dm.set_parent(weld, Some(self.ws)).unwrap();
        self.welds.push(weld);
    }

    fn undo_or_redo(&mut self) {
        if self.rng.below(2) == 0 {
            self.history.undo(&mut self.dm);
        } else {
            self.history.redo(&mut self.dm);
        }
    }

    fn mutate(&mut self) {
        let live = self.live_parts();
        let Some(id) = self.rng.pick(&live) else {
            self.add_part();
            return;
        };
        match self.rng.below(14) {
            0..=2 => {
                let cf = self.random_cframe();
                self.record_set(id, "CFrame", cf);
            }
            3 => {
                let cf = self.random_cframe();
                self.dm.set_property(id, "CFrame", cf).unwrap();
            }
            4 | 5 => {
                let size = self.random_size();
                self.record_set(id, "Size", size);
            }
            6 | 7 => {
                let flag = FLAGS[self.rng.below(FLAGS.len())];
                let now = self
                    .dm
                    .property(id, flag)
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                self.record_set(id, flag, Variant::Bool(!now));
            }
            8 => self.add_part(),
            9 => {
                let to = [None, Some(self.ws), Some(self.model)][self.rng.below(3)];
                self.record_parent(id, to);
            }
            10 => {
                self.dm.destroy(id);
                self.destroyed.push(id);
            }
            11 => match self.rng.below(3) {
                0 => self.add_weld(),
                1 => {
                    if let Some(weld) = self.rng.pick(&self.welds.clone()) {
                        let now = self
                            .dm
                            .property(weld, "Enabled")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(true);
                        self.dm
                            .set_property(weld, "Enabled", Variant::Bool(!now))
                            .unwrap();
                    }
                }
                _ => {
                    if let Some(weld) = self.rng.pick(&self.welds.clone()) {
                        self.dm.set_parent(weld, None).unwrap();
                    }
                }
            },
            12 => {
                let on = self.rng.below(2) == 0;
                self.dm
                    .set_attribute(id, "k", on.then_some(Variant::Bool(on)));
            }
            _ => self.undo_or_redo(),
        }
    }
}

fn fingerprint(world: &mut PhysicsWorld, scene: &mut Scene) -> String {
    let params = default_params(world);
    let mut rays = Vec::new();
    let dm = &mut scene.dm;
    for z in [-2.0_f32, 0.0, 2.0] {
        for y in -4..=4 {
            let hit = world.raycast(
                dm,
                Vector3::new(-60.0, y as f32, z),
                Vector3::new(SPREAD * 2.0, 0.0, 0.0),
                &params,
            );
            rays.push(hit.map(|h| (h.part, h.distance.to_bits())));
        }
    }
    for x in (-30..=SPREAD as i32).step_by(5) {
        let hit = world.raycast(
            dm,
            Vector3::new(x as f32, 40.0, 0.0),
            Vector3::new(0.0, -80.0, 0.0),
            &params,
        );
        rays.push(hit.map(|h| (h.part, h.distance.to_bits())));
    }
    let masses: Vec<_> = scene
        .parts
        .iter()
        .map(|p| world.mass(*p).map(f32::to_bits))
        .collect();
    format!(
        "{rays:?} {} {} {masses:?}",
        world.tracked_parts(),
        world.joint_count()
    )
}

#[test]
fn incremental_sync_matches_a_fresh_world_after_random_edits() {
    let mut compared = 0_u64;
    let mut walked = 0_u64;
    for seed in 0..SEEDS {
        let mut scene = Scene::new(seed);
        let mut world = PhysicsWorld::new();
        fingerprint(&mut world, &mut scene);
        for step in 0..STEPS {
            scene.mutate();
            if scene.rng.below(3) == 0 && step + 1 < STEPS {
                continue;
            }
            let got = fingerprint(&mut world, &mut scene);
            let want = fingerprint(&mut PhysicsWorld::new(), &mut scene);
            assert_eq!(got, want, "seed {seed}, step {step}");
            compared += 1;
        }
        walked += world.full_walks();
    }
    assert!(
        walked < compared,
        "every sync walked the Workspace ({walked} walks, {compared} comparisons), so nothing incremental was checked"
    );
}

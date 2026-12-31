//! `PhysicsWorld`: keeps a rapier world in step with the Workspace of a `DataModel`.

use crate::config::Config;
use crate::convert::{cframe, iso, vec, vector3};
use crate::events::{Collector, TouchEvent};
use crate::groups::CollisionGroups;
use crate::joints::{self, JointKind, JointSpec};
use crate::no_collision_constraint::NoCollide;
use crate::part_state::{self, vector_prop, PartState};
use crate::shapes::build_collider;
use rapier3d::prelude::*;
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant, Vector3};
use std::collections::{BTreeSet, HashMap, HashSet};

mod joint_sync;
mod link_impulse;
mod parts;
mod queries;
mod stepping;
mod sync;

const QUERY_FLAG_BIT: u32 = 100;

pub(crate) fn user_data(id: InstanceId, can_query: bool) -> u128 {
    id.0 as u128 | ((can_query as u128) << QUERY_FLAG_BIT)
}

pub(crate) fn id_of(data: u128) -> InstanceId {
    InstanceId(data as u64)
}

pub(crate) fn can_query(data: u128) -> bool {
    (data >> QUERY_FLAG_BIT) & 1 == 1
}

pub(crate) struct Tracked {
    pub original_mass: Option<Box<MassProperties>>,
    pub body: RigidBodyHandle,
    pub collider: ColliderHandle,
    pub state: PartState,
    pub written: CFrame,
    pub written_lv: Vector3,
    pub written_av: Vector3,
    pub group_version: u64,
}

pub(crate) struct TrackedJoint {
    pub rotation: Option<ImpulseJointHandle>,
    pub handle: ImpulseJointHandle,
    pub spec: JointSpec,
    pub bodies: (RigidBodyHandle, RigidBodyHandle),
}

pub struct PhysicsWorld {
    pub(crate) cfg: Config,
    hulls: crate::mesh_part::Hulls,
    /// (DataModel revision, group table version) right after the last sync or write-back; equal means nothing outside moved.
    synced: Option<(u64, u64)>,
    controlled: HashSet<InstanceId>,
    walks: u64,
    constraints_seen: bool,
    pending_endpoints: HashSet<InstanceId>,
    pipeline: PhysicsPipeline,
    params: IntegrationParameters,
    islands: IslandManager,
    broad: DefaultBroadPhase,
    narrow: NarrowPhase,
    pub(crate) bodies: RigidBodySet,
    pub(crate) colliders: ColliderSet,
    impulse_joints: ImpulseJointSet,
    multibody: MultibodyJointSet,
    ccd: CCDSolver,
    pub(crate) queries: QueryPipeline,
    pub(crate) queries_dirty: bool,
    collector: Collector,
    unanchored: HashSet<InstanceId>,
    pub(crate) parts: HashMap<InstanceId, Tracked>,
    distance_limits: HashSet<ImpulseJointHandle>,
    active_links: BTreeSet<InstanceId>,
    driven_joints: BTreeSet<InstanceId>,
    joint_ids: HashMap<InstanceId, HashSet<InstanceId>>,
    pub(crate) joints: HashMap<InstanceId, TrackedJoint>,
    pub groups: CollisionGroups,
    interrupted: HashSet<(InstanceId, InstanceId)>,
    touching: HashSet<(InstanceId, InstanceId)>,
    no_collide: HashSet<(InstanceId, InstanceId)>,
    accumulator: f64,
    steps: u64,
    /// Frames skipped because every dynamic part was asleep and nothing moved outside.
    idle_frames: u64,
}

impl Default for PhysicsWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl PhysicsWorld {
    pub fn new() -> Self {
        let cfg = Config::load();
        let params = IntegrationParameters {
            dt: (1.0 / cfg.step_hz) as Real,
            ..IntegrationParameters::default()
        };
        let groups = CollisionGroups::new(&cfg.default_group, cfg.max_collision_groups);
        Self {
            cfg,
            hulls: Default::default(),
            pipeline: PhysicsPipeline::new(),
            params,
            islands: IslandManager::new(),
            broad: DefaultBroadPhase::new(),
            narrow: NarrowPhase::new(),
            bodies: RigidBodySet::new(),
            colliders: ColliderSet::new(),
            impulse_joints: ImpulseJointSet::new(),
            multibody: MultibodyJointSet::new(),
            ccd: CCDSolver::new(),
            queries: QueryPipeline::new(),
            queries_dirty: false,
            collector: Collector::default(),
            unanchored: HashSet::new(),
            parts: HashMap::new(),
            distance_limits: HashSet::new(),
            active_links: BTreeSet::new(),
            driven_joints: BTreeSet::new(),
            joint_ids: HashMap::new(),
            joints: HashMap::new(),
            groups,
            interrupted: HashSet::new(),
            touching: HashSet::new(),
            no_collide: HashSet::new(),
            accumulator: 0.0,
            synced: None,
            controlled: HashSet::new(),
            walks: 0,
            constraints_seen: false,
            pending_endpoints: HashSet::new(),
            steps: 0,
            idle_frames: 0,
        }
    }

    /// Number of fixed simulation steps taken so far (determinism checks, tests).
    pub fn steps_taken(&self) -> u64 {
        self.steps
    }

    pub fn tracked_parts(&self) -> usize {
        self.parts.len()
    }

    fn interaction_groups(&self, group: &str) -> InteractionGroups {
        let id = self.groups.id_or_default(group);
        InteractionGroups::new(
            Group::from_bits_truncate(1 << id),
            Group::from_bits_truncate(self.groups.filter_mask(id)),
        )
    }

    fn collider_fields_differ(a: &PartState, b: &PartState) -> bool {
        a.size != b.size
            || a.shape != b.shape
            || a.mesh != b.mesh
            || a.can_collide != b.can_collide
            || a.can_touch != b.can_touch
            || a.can_query != b.can_query
            || a.density != b.density
            || a.friction != b.friction
            || a.elasticity != b.elasticity
    }
}

trait IntoVector3 {
    fn into_vector3(self) -> Vector3;
}

impl IntoVector3 for Vector<Real> {
    fn into_vector3(self) -> Vector3 {
        vector3(&self)
    }
}

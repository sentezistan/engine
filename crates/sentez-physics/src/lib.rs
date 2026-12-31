//! Rigid-body physics over a `DataModel`, built on rapier3d.
//!
//! `PhysicsWorld::step` mirrors the Workspace into rapier, advances it in fixed steps and writes
//! `CFrame` / velocities back. Queries (`raycast`, `blockcast`, `parts_in_box`, ...) live in
//! `queries.rs`; welds and constraints in `joints.rs`; collision groups in `groups.rs`.
//! Tuning and material tables are data: `data/config/engine/physics.toml`.

mod attachment;
pub mod config;
mod convert;
mod events;
mod groups;
mod joints;
pub mod kinematic;
mod massless;
mod mesh_part;
pub use mesh_part::MeshSource;
mod no_collision_constraint;
mod part_state;
mod queries;
mod shapes;
mod wedge_part;
mod world;

pub use events::TouchEvent;
pub use groups::CollisionGroups;
pub use queries::{default_params, OverlapMode, QueryParams, RayHit};
pub use world::PhysicsWorld;

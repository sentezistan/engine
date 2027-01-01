//! The DataModel — Roblox's `game` — as a plain Rust data structure.
//!
//! It knows nothing about Luau, rendering or the editor. Everything that wants to react to
//! a change reads [`DomEvent`]s from [`DataModel::drain_events`]; everything that wants an
//! undoable change goes through [`DataModel::begin_recording`] / [`History`].

pub mod attachment;
pub mod attributes;
pub mod block_character;
pub mod brick_color;
pub mod character;
mod coerce;
pub mod custom_resource;
mod datamodel;
mod error;
mod event;
pub mod gui;
mod history;
pub mod input_actions;
mod instance;
pub mod mesh_part;
pub mod prefab;
mod services;
pub mod starters;
pub use brick_color::{palette as brick_palette, BrickColorChoice};
mod virtual_props;

pub use datamodel::{Changes, DataModel};
pub use error::DomError;
pub use event::DomEvent;
pub use history::{History, Op, RedoBranch};
pub use instance::{Instance, Preserved, PreservedNode};

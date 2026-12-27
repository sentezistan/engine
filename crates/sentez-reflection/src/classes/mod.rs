//! Generated class registry. Each included expression declares a single class.
#![allow(clippy::approx_constant)]

pub mod datatypes;
mod enums;

use crate::schema::{d, ClassDef};
pub(crate) use enums::ENUMS;

pub(crate) static GROUPS: &[&[ClassDef]] =
    &[include!(concat!(env!("OUT_DIR"), "/class_registry.rs"))];

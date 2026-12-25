//! Every class the engine supports, one definition each. See `docs/CLASS-SYSTEM.md`.

mod core;
pub mod datatypes;
mod joints;
mod parts;

use crate::schema::ClassDef;

pub(crate) static GROUPS: &[&[ClassDef]] = &[core::CLASSES, parts::CLASSES, joints::CLASSES];

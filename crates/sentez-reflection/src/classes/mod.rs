//! Every class the engine supports, one definition each. See `docs/CLASS-SYSTEM.md`.

mod characters;
mod core;
pub mod datatypes;
mod joints;
mod parts;
mod scripting;

use crate::schema::ClassDef;

pub(crate) static GROUPS: &[&[ClassDef]] = &[
    core::CLASSES,
    parts::CLASSES,
    joints::CLASSES,
    characters::CLASSES,
    scripting::CLASSES,
];

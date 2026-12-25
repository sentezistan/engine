//! Every class the engine supports, one definition each. See `docs/CLASS-SYSTEM.md`.

mod characters;
mod core;
pub mod datatypes;
mod effects;
mod enums;
mod gui;
mod joints;
mod other;
mod parts;
mod scripting;
mod services;

use crate::schema::ClassDef;

pub(crate) static GROUPS: &[&[ClassDef]] = &[
    core::CLASSES,
    parts::CLASSES,
    joints::CLASSES,
    gui::CLASSES,
    effects::CLASSES,
    services::CLASSES,
    characters::CLASSES,
    scripting::CLASSES,
    other::CLASSES,
];
pub(crate) use enums::ENUMS;

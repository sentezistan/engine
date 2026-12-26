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
    gui::base::CLASSES,
    gui::components::CLASSES,
    gui::objects::CLASSES,
    gui::containers::CLASSES,
    gui::adornments::CLASSES,
    effects::CLASSES,
    services::assets::CLASSES,
    services::social::CLASSES,
    services::studio::CLASSES,
    services::world::CLASSES,
    services::containers::CLASSES,
    services::runtime::CLASSES,
    characters::CLASSES,
    scripting::CLASSES,
    other::CLASSES,
];
pub(crate) use enums::ENUMS;

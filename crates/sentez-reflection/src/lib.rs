//! Reflection database.
//!
//! The DOM, Luau bridge, Properties panel and file loaders never hard-code a class or
//! property: they ask `ClassDb`. Every class and enum is defined once, in `classes/`
//! (see `docs/CLASS-SYSTEM.md`).

mod db;
mod defaults;
mod model;
#[macro_use]
pub mod schema;
pub mod classes;

pub use db::ClassDb;
pub use model::{
    ClassInfo, EnumInfo, EnumItemInfo, MemberInfo, MemberKind, ParamInfo, ValueCategory, ValueType,
};

use std::sync::{Arc, OnceLock};

static EMBEDDED: OnceLock<Arc<ClassDb>> = OnceLock::new();

/// The database of every supported class and enum. Built once, shared everywhere.
pub fn embedded() -> Arc<ClassDb> {
    EMBEDDED
        .get_or_init(|| Arc::new(ClassDb::build(classes::GROUPS, classes::ENUMS)))
        .clone()
}

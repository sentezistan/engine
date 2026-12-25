//! Reflection database.
//!
//! The DOM, Luau bridge, Properties panel and file loaders never hard-code a class or
//! property: they ask `ClassDb`. Updating to a newer Roblox API means replacing
//! `data/schema/*.json` and nothing else. The schema is owned by this repository (see `docs/SCHEMA.md`).

mod db;
mod defaults;
mod model;
mod raw;
#[macro_use]
pub mod schema;
pub mod classes;

#[cfg(test)]
mod migration_tests;

pub use db::{ClassDb, ReflectionError, SchemaSources};
pub use model::{
    ClassInfo, EnumInfo, EnumItemInfo, MemberInfo, MemberKind, ParamInfo, ValueCategory, ValueType,
};

use std::sync::{Arc, OnceLock};

static EMBEDDED: OnceLock<Arc<ClassDb>> = OnceLock::new();

/// The database built from the schema embedded in the binary. Parsed once, shared everywhere.
pub fn embedded() -> Arc<ClassDb> {
    EMBEDDED
        .get_or_init(|| {
            let sources = SchemaSources {
                classes: include_str!("../../../data/schema/classes.json"),
                enums: include_str!("../../../data/schema/enums.json"),
                defaults: include_str!("../../../data/schema/defaults.json"),
                overrides: include_str!("../../../data/schema/default-overrides.json"),
            };
            let mut db = ClassDb::from_schema(&sources).expect("embedded schema is valid");
            db.apply(classes::GROUPS);
            db.apply_enums(classes::ENUMS);
            Arc::new(db)
        })
        .clone()
}

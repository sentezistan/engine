use sentez_reflection::{embedded, MemberKind, ValueCategory};
use std::collections::HashSet;

#[test]
fn every_definition_is_consistent() {
    let db = embedded();
    for class in db.classes() {
        if let Some(parent) = &class.superclass {
            assert!(db.class(parent).is_some(), "{} -> {parent}", class.name);
        }
        let mut seen = HashSet::new();
        for member in &class.members {
            assert!(
                seen.insert(&member.name),
                "{}.{} twice",
                class.name,
                member.name
            );
            if let MemberKind::Property { ty, .. } = &member.kind {
                if ty.category == ValueCategory::Enum {
                    assert!(db.enum_info(&ty.name).is_some(), "Enum.{}", ty.name);
                }
            }
        }
    }
}

#[test]
fn hierarchy_resolves_and_defaults_load() {
    let db = embedded();
    assert!(db.is_a("Part", "BasePart") && db.is_a("Part", "Instance"));
    assert!(db.is_creatable("Part") && db.is_service("Workspace"));
    assert!(db.default_value("Part", "Anchored").is_some());
    assert!(db.enum_info("Material").is_some());
    assert!(!db.version.is_empty());
}

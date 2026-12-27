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
fn signatures_distinguish_external_types_from_registered_classes() {
    let db = embedded();
    let check = |ty: &sentez_reflection::ValueType| match ty.category {
        ValueCategory::Class => assert!(db.class(&ty.name).is_some(), "{}", ty.name),
        ValueCategory::ExternalClass => assert!(db.class(&ty.name).is_none(), "{}", ty.name),
        _ => {}
    };
    let mut seen = HashSet::new();
    for class in db.classes() {
        assert!(seen.insert(&class.name));
        for member in &class.members {
            match &member.kind {
                MemberKind::Property { ty, .. } => check(ty),
                MemberKind::Function { params, returns }
                | MemberKind::Callback { params, returns } => {
                    check(returns);
                    for p in params {
                        check(&p.ty);
                    }
                }
                MemberKind::Event { params } => {
                    for p in params {
                        check(&p.ty);
                    }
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

#[test]
fn registry_keeps_required_bases_and_excludes_retired_classes() {
    let db = embedded();
    for (class, base) in [
        ("LocalScript", "BaseScript"),
        ("ScreenGui", "GuiBase"),
        ("Snap", "JointInstance"),
        ("NumberValue", "ValueBase"),
    ] {
        assert!(db.is_a(class, base), "{class}");
    }
    for name in [
        "MarketplaceService",
        "DataStoreService",
        "RemoteEvent",
        "ParticleEmitter",
    ] {
        assert!(db.class(name).is_none(), "{name}");
    }
}

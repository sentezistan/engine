use sentez_reflection::{embedded, MemberKind};

const BASELINE: &str = include_str!("../../../data/schema/baseline.toml");

fn baseline(key: &str) -> usize {
    BASELINE
        .lines()
        .find_map(|l| l.strip_prefix(key)?.trim_start().strip_prefix('='))
        .unwrap_or_else(|| panic!("baseline.toml lacks {key}"))
        .trim()
        .parse()
        .unwrap()
}

fn count(kind: fn(&MemberKind) -> bool) -> usize {
    embedded()
        .classes()
        .flat_map(|c| c.members.iter())
        .filter(|m| kind(&m.kind))
        .count()
}

#[test]
fn schema_is_at_least_as_complete_as_the_legacy_dump() {
    let db = embedded();
    assert!(db.classes().count() >= baseline("classes"));
    assert!(db.enums().count() >= baseline("enums"));
    assert!(db.enums().map(|e| e.items.len()).sum::<usize>() >= baseline("enum_items"));
    assert!(count(|k| matches!(k, MemberKind::Property { .. })) >= baseline("properties"));
    assert!(count(|k| matches!(k, MemberKind::Function { .. })) >= baseline("functions"));
    assert!(count(|k| matches!(k, MemberKind::Event { .. })) >= baseline("events"));
    assert!(count(|k| matches!(k, MemberKind::Callback { .. })) >= baseline("callbacks"));
}

#[test]
fn hierarchy_resolves_and_defaults_load() {
    let db = embedded();
    assert!(db.is_a("Part", "BasePart") && db.is_a("Part", "Instance"));
    assert!(db.is_creatable("Part") && db.is_service("Workspace"));
    for class in db.classes() {
        if let Some(parent) = &class.superclass {
            assert!(db.class(parent).is_some(), "{} -> {parent}", class.name);
        }
    }
    assert!(db.default_value("Part", "Anchored").is_some());
    assert!(db.enum_info("Material").is_some());
    assert!(!db.version.is_empty());
}

#[test]
fn schema_does_not_depend_on_the_legacy_dump() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
    assert!(!root.join("api").exists());
    for file in ["classes", "enums", "defaults", "default-overrides"] {
        assert!(root.join("schema").join(format!("{file}.json")).exists());
    }
}

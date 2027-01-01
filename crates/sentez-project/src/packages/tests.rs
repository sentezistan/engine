use super::*;
use crate::place;

fn manifest(name: &str, version: &str, dependencies: &[(&str, &str)]) -> Manifest {
    Manifest {
        name: name.into(),
        version: version.into(),
        dependencies: dependencies.iter().map(|&(k, v)| (k.into(), v.into())).collect(),
        modules: BTreeMap::from([("Main".into(), "return 1".into())]),
    }
}

#[test]
fn batch_order_is_irrelevant_and_updates_preserve_module_ids() {
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    let core = manifest("Core", "1.0.0", &[]);
    let app = manifest("App", "1.2.0", &[("Core", "^1.0")]);
    install(&mut dm, &[app, core]).unwrap();
    let json = place::to_json(&dm).unwrap();
    let (mut dm, warnings) = place::from_json(db, &json).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let root = inventory(&dm).unwrap()["Core"].id;
    let module = dm.children(root)[0];
    assert!(remove(&mut dm, "Core").is_err());
    assert!(install(&mut dm, &[manifest("Core", "2.0.0", &[])]).is_err());
    assert!(install(&mut dm, &[manifest("Core", "0.9.0", &[])]).is_err());
    let mut patch = manifest("Core", "1.0.1", &[]);
    patch.modules.insert("Main".into(), "return 2".into());
    install(&mut dm, &[patch]).unwrap();
    assert_eq!(dm.children(root), &[module]);
    assert_eq!(dm.property(module, n::Source), Some(Variant::String("return 2".into())));
    remove(&mut dm, "App").unwrap();
    let link = dm.create(n::ObjectValue).unwrap();
    let ws = dm.find_service(n::Workspace).unwrap();
    dm.set_parent(link, Some(ws)).unwrap();
    dm.set_property(link, n::Value, Variant::Ref(Some(module))).unwrap();
    assert!(remove(&mut dm, "Core").is_err());
    dm.set_property(link, n::Value, Variant::Ref(None)).unwrap();
    remove(&mut dm, "Core").unwrap();
    assert!(inventory(&dm).unwrap().is_empty());
}

#[test]
fn bad_batches_leave_the_project_unchanged() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let a = manifest("A", "1.0.0", &[("B", "*")]);
    let b = manifest("B", "1.0.0", &[("A", "1")]);
    let before = place::to_json(&dm).unwrap();
    assert!(install(&mut dm, std::slice::from_ref(&a)).is_err());
    assert!(install(&mut dm, &[a, b]).is_err());
    assert!(install(&mut dm, &[manifest("Bad", "broken", &[])]).is_err());
    let item = manifest("Duplicate", "1.0.0", &[]);
    assert!(install(&mut dm, &[item.clone(), item]).is_err());
    assert_eq!(place::to_json(&dm).unwrap(), before);
}

#[test]
fn example_package_is_readable() {
    let m = Manifest::parse(include_str!("../../../../examples/packages/MathKit.snpkg")).unwrap();
    assert_eq!(m.name, "MathKit");
    assert!(m.modules.contains_key("Main"));
}

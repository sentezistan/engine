use sentez_dom::DataModel;
use sentez_project::{place, templates, ProjectError};
use sentez_types::Variant;

fn model() -> (DataModel, sentez_types::InstanceId) {
    let dm = DataModel::new(sentez_reflection::embedded());
    let mut dm = dm;
    let ws = dm.get_service("Workspace").unwrap();
    (dm, ws)
}

#[test]
fn templates_roundtrip_is_stable() {
    for t in templates::builtin() {
        let dm = templates::instantiate(sentez_reflection::embedded(), &t).unwrap();
        let a = place::to_json(&dm).unwrap();
        let (dm2, w) = place::from_json(sentez_reflection::embedded(), &a).unwrap();
        assert!(w.is_empty(), "{w:?}");
        assert_eq!(a, place::to_json(&dm2).unwrap());
    }
}

fn refused(dm: &DataModel, needle: &str) {
    match place::to_json(dm) {
        Err(ProjectError::Unreadable { line, .. }) => assert!(line.contains(needle), "{line}"),
        other => panic!("a file that cannot be read back was produced: {other:?}"),
    }
}

#[test]
fn nonfinite_numbers_are_refused_before_anything_is_written() {
    for v in [f64::NAN, f64::INFINITY] {
        let (mut dm, ws) = model();
        let p = dm.create("Part").unwrap();
        dm.set_parent(p, Some(ws)).unwrap();
        dm.set_property(p, "Transparency", Variant::Float(v))
            .unwrap();
        refused(&dm, "Transparency");
    }
    let (mut dm, ws) = model();
    dm.set_attribute(ws, "marker", Some(Variant::Float(f64::NAN)));
    refused(&dm, "marker");
    let p = dm.create("Part").unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    let bad = sentez_types::Vector3::new(f32::NAN, 1.0, 1.0);
    dm.set_attribute(ws, "marker", None);
    dm.set_property(p, "Size", Variant::Vector3(bad)).unwrap();
    assert!(matches!(
        place::to_json(&dm),
        Err(ProjectError::Unreadable { .. })
    ));
}

#[test]
fn a_refused_save_leaves_the_existing_file_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.snplace");
    let (mut dm, ws) = model();
    place::save(&dm, &path).unwrap();
    let good = std::fs::read(&path).unwrap();
    dm.set_attribute(ws, "marker", Some(Variant::Float(f64::NAN)));
    assert!(place::save(&dm, &path).is_err());
    assert_eq!(std::fs::read(&path).unwrap(), good);
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
    let model_file = dir.path().join("m.snmodel");
    assert!(place::save_selection(&dm, &[ws], &model_file).is_err());
    assert!(!model_file.exists());
}

#[test]
fn attributes_tags_refs_metadata_roundtrip() {
    let (mut dm, ws) = model();
    let a = dm.create("Part").unwrap();
    let b = dm.create("Part").unwrap();
    dm.set_parent(a, Some(ws)).unwrap();
    dm.set_parent(b, Some(ws)).unwrap();
    dm.set_attribute(a, "n", Some(Variant::Int(i64::MAX)));
    dm.set_attribute(a, "f", Some(Variant::Float(0.1)));
    dm.add_tag(b, "t");
    dm.set_metadata("k", Some("v".into()));
    let m = dm.create("Model").unwrap();
    dm.set_parent(m, Some(ws)).unwrap();
    let _ = dm.set_property(m, "PrimaryPart", Variant::Ref(Some(b)));
    let json = place::to_json(&dm).unwrap();
    let (dm2, w) = place::from_json(sentez_reflection::embedded(), &json).unwrap();
    assert!(w.is_empty(), "{w:?}");
    assert_eq!(json, place::to_json(&dm2).unwrap());
}

#[test]
fn a_written_file_always_reads_back_however_deep_the_tree() {
    let mut refused_at = None;
    for depth in [1usize, 10, 40, 100, 300] {
        let (mut dm, ws) = model();
        let mut parent = ws;
        for _ in 0..depth {
            let m = dm.create("Model").unwrap();
            dm.set_parent(m, Some(parent)).unwrap();
            parent = m;
        }
        match place::to_json(&dm) {
            Ok(json) => {
                assert!(place::from_json(sentez_reflection::embedded(), &json).is_ok());
            }
            Err(e) => {
                assert!(matches!(e, ProjectError::Unreadable { .. }), "{e}");
                refused_at.get_or_insert(depth);
            }
        }
    }
    assert_eq!(refused_at, Some(100));
}

#[test]
fn a_model_file_with_a_service_never_writes_into_the_live_service() {
    let (mut dm, ws) = model();
    let part = dm.create("Part").unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    dm.set_attribute(ws, "marker", Some(Variant::Int(1)));
    let json = place::selection_to_json(&dm, &[ws]).unwrap();
    dm.set_attribute(ws, "marker", Some(Variant::Int(2)));
    let folder = dm.create("Folder").unwrap();
    dm.set_parent(folder, Some(ws)).unwrap();
    let before = place::to_json(&dm).unwrap();
    assert!(place::import_model(&mut dm, &json, folder).is_err());
    assert_eq!(place::to_json(&dm).unwrap(), before);
}

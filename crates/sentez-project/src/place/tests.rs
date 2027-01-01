use super::write::{atomic_write, persist};
use super::*;

#[test]
fn custom_resource_schema_and_shared_links_round_trip() {
    use sentez_types::names as n;
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    let ws = dm.get_service(n::Workspace).unwrap();
    let schema = dm.create(n::ResourceSchema).unwrap();
    let resource = dm.create(n::CustomResource).unwrap();
    dm.set_parent(schema, Some(ws)).unwrap();
    dm.set_parent(resource, Some(ws)).unwrap();
    dm.set_property(resource, n::Schema, Variant::Ref(Some(schema)))
        .unwrap();
    for field in ["Price", "Size"] {
        dm.set_resource_field(schema, field, Some(Variant::Float(5.)))
            .unwrap();
    }
    dm.set_resource_field(resource, "Price", Some(Variant::Float(7.)))
        .unwrap();
    for _ in 0..2 {
        let link = dm.create(n::ObjectValue).unwrap();
        dm.set_parent(link, Some(ws)).unwrap();
        dm.set_property(link, n::Value, Variant::Ref(Some(resource)))
            .unwrap();
    }
    let (back, warnings) = from_json(db, &to_json(&dm).unwrap()).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let ws = back.find_service(n::Workspace).unwrap();
    let resource = back.find_first_child_of_class(ws, n::CustomResource).unwrap();
    let links: Vec<_> = back
        .children(ws)
        .iter()
        .filter(|&&id| back.is_a(id, n::ObjectValue))
        .map(|&id| back.property(id, n::Value).unwrap())
        .collect();
    assert_eq!(links, vec![Variant::Ref(Some(resource)); 2]);
    assert_eq!(back.resource_field(resource, "Price").unwrap(), &Variant::Float(7.));
    assert_eq!(back.resource_field(resource, "Size").unwrap(), &Variant::Float(5.));
    assert!(back.attribute(resource, "Size").is_none());
}

#[test]
fn audit_model_roundtrip() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let root = dm.create("Model").unwrap();
    let part = dm.create("Part").unwrap();
    dm.set_parent(root, Some(ws)).unwrap();
    dm.set_parent(part, Some(root)).unwrap();
    for ids in [[root, part, root], [part, root, part]] {
        let json = selection_to_json(&dm, &ids).unwrap();
        let (created, warnings) = import_model(&mut dm, &json, ws).unwrap();
        assert!(warnings.is_empty());
        assert_eq!(created.len(), 1);
        assert_eq!(dm.children(created[0]).len(), 1);
    }
}

#[test]
fn audit_model_duplicate_key() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service("Workspace").unwrap();
    let before = to_json(&dm).unwrap();
    let json = r#"{"format":"sentez-engine-model","version":1,"api_version":"test","children":[{"class":"Model","key":7,"children":[{"class":"Part","key":7}]}]}"#;
    assert!(import_model(&mut dm, json, ws).is_err());
    assert_eq!(to_json(&dm).unwrap(), before);
}

#[test]
fn unknown_parent_reports_recognized_descendants() {
    let db = sentez_reflection::embedded();
    let json = r#"{"format":"sentez-engine-place","version":1,"api_version":"test","children":[{"class":"FutureParent","children":[{"class":"Part"}]},{"class":"Folder"}]}"#;
    let (dm, warnings) = from_json(db, json).unwrap();
    assert_eq!(warnings.len(), 1);
    assert!(warnings[0].contains("FutureParent") && warnings[0].contains("Part"));
    assert_eq!(dm.children(dm.root()).len(), 1);
    assert_eq!(dm.class(dm.children(dm.root())[0]), Some("Folder"));
}

#[test]
fn partial_write_preserves_old_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("game.snplace");
    std::fs::write(&path, b"original").unwrap();
    let result = atomic_write(
        &path,
        |f| {
            f.write_all(b"half")?;
            Err(io::ErrorKind::WriteZero.into())
        },
        persist,
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::WriteZero);
    assert_eq!(std::fs::read(path).unwrap(), b"original");
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
}

#[test]
fn failed_replace_preserves_old_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("game.snplace");
    std::fs::write(&path, b"original").unwrap();
    let result = atomic_write(
        &path,
        |f| f.write_all(b"complete"),
        |tmp, dest| {
            assert_eq!(tmp.path().parent(), dest.parent());
            assert_eq!(std::fs::read(tmp.path()).unwrap(), b"complete");
            Err(io::ErrorKind::PermissionDenied.into())
        },
    );
    assert_eq!(result.unwrap_err().kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(std::fs::read(path).unwrap(), b"original");
    assert_eq!(dir.path().read_dir().unwrap().count(), 1);
}

#[test]
fn replaced_place_reopens_and_model_uses_same_writer() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("game.snplace");
    std::fs::write(&path, b"original").unwrap();
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    let ws = dm.get_service("Workspace").unwrap();
    save(&dm, &path).unwrap();
    let (back, warnings) = load(db, &path).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(to_json(&back).unwrap(), to_json(&dm).unwrap());
    let model = dir.path().join("part.snmodel");
    save_selection(&dm, &[ws], &model).unwrap();
    assert_eq!(
        std::fs::read_to_string(model).unwrap(),
        selection_to_json(&dm, &[ws]).unwrap()
    );
}

#[test]
fn roundtrip_preserves_tree_and_props() {
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    let ws = dm.get_service("Workspace").unwrap();
    let p = dm.create("Part").unwrap();
    dm.set_property(p, "Anchored", Variant::Bool(true)).unwrap();
    dm.set_property(p, "Name", crate::string("Floor")).unwrap();
    dm.set_parent(p, Some(ws)).unwrap();
    let json = to_json(&dm).unwrap();
    let (dm2, warnings) = from_json(db, &json).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    let ws2 = dm2.find_service("Workspace").unwrap();
    let f = dm2.find_first_child(ws2, "Floor", false).unwrap();
    assert_eq!(dm2.property(f, "Anchored"), Some(Variant::Bool(true)));
    assert_eq!(to_json(&dm2).unwrap(), json);
}

#[test]
fn metadata_survives_a_save_and_load() {
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    dm.set_metadata("collision_groups", Some("x".into()));
    let (back, _) = from_json(db, &to_json(&dm).unwrap()).unwrap();
    assert_eq!(back.metadata("collision_groups"), Some("x"));
}

#[test]
fn model_files_round_trip_a_subtree() {
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db);
    let ws = dm.get_service("Workspace").unwrap();
    let model = dm.create("Model").unwrap();
    let part = dm.create("Part").unwrap();
    dm.set_property(part, "Name", crate::string("Brick"))
        .unwrap();
    dm.set_parent(part, Some(model)).unwrap();
    dm.set_parent(model, Some(ws)).unwrap();
    let json = selection_to_json(&dm, &[model]).unwrap();
    let (created, warnings) = import_model(&mut dm, &json, ws).unwrap();
    assert!(warnings.is_empty());
    assert_eq!(created.len(), 1);
    assert_eq!(dm.class(created[0]), Some("Model"));
    assert!(dm.find_first_child(created[0], "Brick", false).is_some());
    let place_json = to_json(&dm).unwrap();
    assert!(import_model(&mut dm, &place_json, ws).is_err());
}

#[test]
fn remaps_forward_and_duplicate_named_targets() {
    let db = sentez_reflection::embedded();
    let mut dm = DataModel::new(db.clone());
    let ws = dm.get_service("Workspace").unwrap();
    let mut add = |class: &str, parent| {
        let id = dm.create_unchecked(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        id
    };
    let m = add("Model", ws);
    let w = add("WeldConstraint", m);
    let rope = add("RopeConstraint", m);
    let a = add("Part", m);
    let b = add("Part", m);
    let x = add("Attachment", a);
    let y = add("Attachment", b);
    let cam = add("Camera", ws);
    for (owner, name, target) in [
        (ws, "CurrentCamera", cam),
        (m, "PrimaryPart", b),
        (w, "Part0", a),
        (w, "Part1", b),
        (rope, "Attachment0", x),
        (rope, "Attachment1", y),
    ] {
        dm.set_property(owner, name, Variant::Ref(Some(target)))
            .unwrap();
    }
    let json = to_json(&dm).unwrap();
    let (back, warnings) = from_json(db, &json).unwrap();
    assert!(warnings.is_empty(), "{warnings:?}");
    assert_eq!(json, to_json(&back).unwrap());
    let model = selection_to_json(&dm, &[m]).unwrap();
    let (ids, warnings) = import_model(&mut dm, &model, ws).unwrap();
    assert!(warnings.is_empty());
    let children = dm.children(ids[0]);
    let [wc, rc, p, q] = children else { panic!() };
    for (owner, name, target) in [
        (ids[0], "PrimaryPart", *q),
        (*wc, "Part0", *p),
        (*wc, "Part1", *q),
        (*rc, "Attachment0", dm.children(*p)[0]),
        (*rc, "Attachment1", dm.children(*q)[0]),
    ] {
        assert_eq!(dm.property(owner, name), Some(Variant::Ref(Some(target))));
    }
}

/// The temporary file a save goes through is private; the saved place must not end up that way.
#[cfg(unix)]
#[test]
fn saving_keeps_the_file_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    let dm = DataModel::new(sentez_reflection::embedded());

    // A new place gets the same mode as any other new file under this umask.
    let plain = dir.path().join("plain");
    std::fs::write(&plain, b"").unwrap();
    let path = dir.path().join("game.snplace");
    save(&dm, &path).unwrap();
    assert_eq!(mode(&path), mode(&plain));

    // Saving over a file keeps what its owner chose.
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o640)).unwrap();
    save(&dm, &path).unwrap();
    assert_eq!(mode(&path), 0o640);
}

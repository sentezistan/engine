use super::*;
use crate::panels::assets::files;
use sentez_project::pack;
use sentez_types::Variant;

const TRI: &[u8] = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";

#[test]
fn rename_preserves_saved_reference_and_export() {
    let tmp = tempfile::tempdir().unwrap();
    let mut s = EditorSession::new();
    let project = crate::project_folder::create(tmp.path(), "demo", &s.dm.borrow(), None).unwrap();
    let place = project.join("game.snplace");
    s.open(place.clone());
    let dir = root(&s).unwrap();
    let old = "project://tri.obj";
    let new = "project://models/moved.obj";
    files::import(&dir, "tri.obj", TRI).unwrap();
    assert!(!dir.join(index::filename()).exists());
    let key = reference(&s, old).unwrap();
    assert!(key.starts_with(index::prefix()));
    assert_eq!(reference(&s, old).unwrap(), key);
    let object = {
        let mut dm = s.dm.borrow_mut();
        let ws = dm.get_service("Workspace").unwrap();
        let obj = dm.create("MeshPart").unwrap();
        dm.set_parent(obj, Some(ws)).unwrap();
        obj
    };
    s.set_property(object, "MeshId", Variant::Content(key.clone()));
    s.save_to(place.clone()).unwrap();
    fs::create_dir(dir.join("models")).unwrap();
    files::rename_asset(&mut s, &dir.join("tri.obj"), old, "models/moved.obj").unwrap();
    assert!(!dir.join("tri.obj").exists());
    assert_eq!(reference(&s, new).unwrap(), key);
    s.open(place.clone());
    assert!(s.protects_asset(&key));
    assert_eq!(files::uses(&s, new).len(), 1);
    assert!(sentez_render::mesh_extent(&dir, &key).is_ok());
    let mut list = Vec::new();
    files::scan(&dir, &mut list, || false).unwrap();
    assert_eq!(list, [new]);

    let output = tmp.path().join("export");
    fs::create_dir(&output).unwrap();
    pack::copy_assets(&place, &output.join("game")).unwrap();
    let exported = output.join("assets");
    assert!(pack::missing_assets(&s.dm.borrow(), &exported).is_empty());
    assert_eq!(fs::read(project_file(&exported, &key).unwrap()).unwrap(), TRI);
}

#[test]
fn deleting_and_reusing_a_name_does_not_revive_old_id() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let path = dir.join("tri.obj");
    let id = "project://tri.obj";
    fs::write(&path, TRI).unwrap();
    let key = bind(dir, id).unwrap();
    let mut edit = Edit::begin(dir).unwrap();
    assert!(Edit::begin(dir).is_err());
    edit.delete(id, &path).unwrap();
    drop(edit);
    fs::write(&path, TRI).unwrap();
    assert_ne!(key, bind(dir, id).unwrap());
    assert!(project_file(dir, &key).is_none());
}

#[test]
fn invalid_mapping_cannot_escape_project_or_be_silently_replaced() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("assets");
    fs::create_dir(&dir).unwrap();
    fs::write(tmp.path().join("outside.obj"), TRI).unwrap();
    fs::write(dir.join("tri.obj"), TRI).unwrap();
    let path = dir.join(index::filename());
    let invalid = r#""project://id:a.obj" = "project://../outside.obj""#;
    fs::write(&path, invalid).unwrap();
    assert!(project_file(&dir, "project://id:a.obj").is_none());
    assert!(bind(&dir, "project://tri.obj").is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), invalid);
    assert!(project_file(&dir, "project://tri.obj").is_some());
}

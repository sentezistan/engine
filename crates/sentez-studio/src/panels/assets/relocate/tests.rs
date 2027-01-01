use super::*;

const MODEL: &str = r#"{
    "asset": {"version": "2.0"},
    "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
    "buffers": [{"byteLength": 36, "uri": "./tri.bin"}],
    "bufferViews": [{"buffer": 0, "byteLength": 36}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3,
                   "type": "VEC3", "min": [0,0,0], "max": [1,1,0]}]
}"#;

#[test]
fn model_move_stages_siblings_and_preserves_existing_files() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let source = root.join("tri.gltf");
    let dir = root.join("models");
    let target = "models/other.gltf";
    let buffer = dir.join("tri.bin");
    let bytes: Vec<_> = [0.0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect();
    fs::create_dir(&dir).unwrap();
    fs::write(&source, MODEL).unwrap();
    fs::write(root.join("tri.bin"), &bytes).unwrap();
    fs::write(&buffer, b"conflict").unwrap();
    assert!(Staged::prepare(&root, &source, target).is_err());
    assert_eq!(fs::read(&buffer).unwrap(), b"conflict");
    assert!(!root.join(target).exists());
    fs::remove_file(&buffer).unwrap();
    let staged = Staged::prepare(&root, &source, target).unwrap();
    assert_eq!(fs::read(&buffer).unwrap(), bytes);
    drop(staged);
    assert!(!buffer.exists());
    assert!(!root.join(target).exists());
    assert!(root.join("tri.bin").is_file());
    fs::write(&buffer, &bytes).unwrap();
    Staged::prepare(&root, &source, target).unwrap().commit();
    assert!(sentez_render::mesh_extent(&root, "project://models/other.gltf").is_ok());
}

#[test]
fn destinations_are_existing_project_folders_only() {
    let tmp = tempfile::tempdir().unwrap();
    for path in ["../x.png", "/x.png", "C:/x.png", "missing/x.png", "x\\y.png"] {
        assert!(destination(tmp.path(), path).is_err(), "{path}");
    }
    assert!(destination(tmp.path(), index::filename()).is_err());
}

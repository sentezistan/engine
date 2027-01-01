use super::*;
use std::fs;

const MODEL: &str = r#"{
    "asset": {"version": "2.0"},
    "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0}}]}],
    "buffers": [{"byteLength": 36, "uri": "./tri.bin"}],
    "bufferViews": [{"buffer": 0, "byteLength": 36}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": 3,
                   "type": "VEC3", "min": [0,0,0], "max": [1,1,0]}]
}"#;

fn triangle() -> Vec<u8> {
    [0.0_f32, 0., 0., 1., 0., 0., 0., 1., 0.]
        .into_iter()
        .flat_map(f32::to_le_bytes)
        .collect()
}

fn expire(path: &Path) {
    let key = stamp(&path.canonicalize().unwrap()).unwrap();
    let mut cache = MESHES.lock().unwrap();
    cache.get_mut(&key).unwrap().checked -= Duration::from_millis(POLICY.refresh_ms);
}

#[test]
fn missing_buffer_recovers_without_touching_model() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("tri.gltf");
    let id = format!("{}tri.gltf", project_prefix());
    fs::write(&path, MODEL).unwrap();
    assert!(load_project_asset(root, &id).is_err());
    fs::write(root.join("tri.bin"), triangle()).unwrap();
    expire(&path);
    let asset = load_project_asset(root, &id).unwrap();
    expire(&path);
    assert!(Arc::ptr_eq(&asset, &load_project_asset(root, &id).unwrap()));
}

#[test]
fn imported_model_tracks_external_buffer_after_cache_insert() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.join("tri.gltf");
    let id = format!("{}tri.gltf", project_prefix());
    fs::write(root.join("tri.bin"), triangle()).unwrap();
    let import = prepare_project_import(root, "tri.gltf", MODEL.as_bytes()).unwrap();
    fs::write(&path, MODEL).unwrap();
    import.cache(&path.canonicalize().unwrap());
    assert!(cached_asset(root, &id).is_some());
    fs::write(root.join("tri.bin"), []).unwrap();
    expire(&path);
    assert!(cached_asset(root, &id).is_none());
    assert!(load_project_asset(root, &id).is_err());
}

use super::*;
use std::fs;

#[test]
fn unloaded_models_protect_nested_files_without_matching_other_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let dir = root.join("models");
    fs::create_dir(&dir).unwrap();
    fs::write(root.join("tile a.png"), []).unwrap();
    fs::write(dir.join("tile a.png"), []).unwrap();
    fs::write(dir.join("mesh.bin"), []).unwrap();
    fs::write(
        dir.join("a.gltf"),
        r#"{"images":[{"uri":"./tile%20a.png"},{"uri":"tile%20a.png"},{"uri":"data:image/png;base64,AA=="}],"buffers":[{"uri":"mesh.bin"}]}"#,
    )
    .unwrap();
    fs::write(dir.join("b.obj"), "mtllib sample.mtl\n").unwrap();
    fs::write(dir.join("sample.mtl"), "newmtl x\nmap_Kd wall.png").unwrap();
    fs::write(dir.join("wall.png"), []).unwrap();
    fs::write(dir.join("broken.gltf"), "{").unwrap();
    let mut ids = Vec::new();
    files::scan(root, &mut ids, || false).unwrap();
    let graph = Index::build(root, &ids, || false);
    assert_eq!(graph.skipped, 1);
    for id in ["project://models/mesh.bin", "project://models/tile a.png"] {
        assert_eq!(graph.users(id), ["project://models/a.gltf"]);
    }
    for id in ["project://models/sample.mtl", "project://models/wall.png"] {
        assert_eq!(graph.users(id), ["project://models/b.obj"]);
    }
    assert!(graph.users("project://tile a.png").is_empty());
    assert!(Index::build(root, &ids, || true).users.is_empty());
    fs::write(dir.join("sample.mtl"), "newmtl x").unwrap();
    let fresh = Index::build(root, &ids, || false);
    assert!(fresh.users("project://models/wall.png").is_empty());
}

#[test]
fn glb_reads_external_uris_without_parsing_binary_chunk() {
    let json = br#"{"images":[{"uri":"paint.png"}]}"#;
    let mut bytes = b"glTF".to_vec();
    bytes.extend(2u32.to_le_bytes());
    bytes.extend((json.len() as u32 + 32).to_le_bytes());
    bytes.extend((json.len() as u32).to_le_bytes());
    bytes.extend(b"JSON");
    bytes.extend(json);
    bytes.extend(4u32.to_le_bytes());
    bytes.extend(b"BIN\0");
    bytes.extend([255; 4]);
    let names = FormatRegistry::embedded()
        .dependencies("model.glb", bytes.as_slice(), &ImportContext::default())
        .unwrap();
    assert_eq!(names.into_iter().collect::<Vec<_>>(), ["paint.png"]);
}

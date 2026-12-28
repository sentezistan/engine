//! A skinned MeshPart that is not the default character: a two-joint triangle from a project file.

use sentez_dom::DataModel;
use sentez_types::{names as n, CFrame, Color3, Variant, Vector3};

fn glb() -> Vec<u8> {
    let mut bin = Vec::new();
    for v in [[-1.0f32, 0.0, -0.5], [1.0, 0.0, 0.5], [0.0, 2.0, 0.0]] {
        v.iter()
            .for_each(|x| bin.extend_from_slice(&x.to_le_bytes()));
    }
    for joint in [0u16, 0, 1] {
        for j in [joint, 0, 0, 0] {
            bin.extend_from_slice(&j.to_le_bytes());
        }
    }
    for _ in 0..3 {
        for w in [1.0f32, 0.0, 0.0, 0.0] {
            bin.extend_from_slice(&w.to_le_bytes());
        }
    }
    for i in [0u16, 1, 2, 0] {
        bin.extend_from_slice(&i.to_le_bytes());
    }
    let json = r#"{"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0,1]}],
"nodes":[{"name":"body","mesh":0,"skin":0},{"name":"hip","children":[2]},{"name":"tip"}],
"skins":[{"joints":[1,2]}],
"meshes":[{"primitives":[{"attributes":{"POSITION":0,"JOINTS_0":1,"WEIGHTS_0":2},"indices":3}]}],
"buffers":[{"byteLength":116}],
"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":24},
{"buffer":0,"byteOffset":60,"byteLength":48},{"buffer":0,"byteOffset":108,"byteLength":6}],
"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[-1,0,-0.5],"max":[1,2,0.5]},
{"bufferView":1,"componentType":5123,"count":3,"type":"VEC4"},
{"bufferView":2,"componentType":5126,"count":3,"type":"VEC4"},
{"bufferView":3,"componentType":5123,"count":3,"type":"SCALAR"}]}"#;
    let mut json = json.as_bytes().to_vec();
    json.resize(json.len().next_multiple_of(4), b' ');
    let mut out = b"glTF".to_vec();
    let total = 12 + 8 + json.len() + 8 + bin.len();
    for word in [2, total as u32, json.len() as u32] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}

#[test]
fn any_skinned_mesh_part_is_drawn_from_its_own_file_and_follows_its_bones() {
    let dir = std::env::temp_dir().join(format!("sentez-skin-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("flag.glb"), glb()).unwrap();
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.find_service(n::Workspace).unwrap();
    let mesh = dm.create("MeshPart").unwrap();
    for (name, value) in [
        (n::MeshId, Variant::Content("project://flag.glb".into())),
        (n::CFrame, Variant::CFrame(CFrame::IDENTITY)),
        (n::Size, Variant::Vector3(Vector3::new(4.0, 4.0, 2.0))),
        (n::Color, Variant::Color3(Color3::new(1.0, 1.0, 1.0))),
    ] {
        dm.set_property(mesh, name, value).unwrap();
    }
    dm.set_parent(mesh, Some(ws)).unwrap();
    let bone = dm.create("Bone").unwrap();
    dm.set_property(bone, n::Name, Variant::String("tip".into()))
        .unwrap();
    dm.set_parent(bone, Some(mesh)).unwrap();

    assert!(
        sentez_render::extract(&dm).skinned.is_empty(),
        "no assets folder: a box"
    );
    let rest = sentez_render::extract_with(&dm, Some(&dir));
    assert_eq!(rest.skinned.len(), 1);
    assert!(rest.parts.is_empty());
    let draw = &rest.skinned[0];
    assert_eq!(draw.asset.triangle_count(), 1);
    let (low, high) = draw.asset.bounds(&draw.palette);
    assert!((high - low - sentez_types::glam::Vec3::new(4.0, 4.0, 2.0)).length() < 1e-4);

    let original = sentez_render::bone_world(&dm, bone, Some(&dir)).unwrap();
    let edit = CFrame::from_position(Vector3::new(1., 0., 0.));
    dm.set_property(bone, n::CFrame, Variant::CFrame(edit))
        .unwrap();
    let changed = sentez_render::bone_world(&dm, bone, Some(&dir)).unwrap();
    assert!(((changed.position - original.position).magnitude() - 1.).abs() < 1e-4);
    dm.set_property(bone, n::CFrame, Variant::CFrame(CFrame::IDENTITY))
        .unwrap();
    let turn = CFrame::from_position(Vector3::new(0.0, 1.0, 0.0));
    dm.set_property(bone, n::Transform, Variant::CFrame(turn))
        .unwrap();
    let posed = sentez_render::extract_with(&dm, Some(&dir));
    let (_, moved) = posed.skinned[0].asset.bounds(&posed.skinned[0].palette);
    assert!(moved.y > high.y + 0.5);
    std::fs::remove_dir_all(dir).unwrap();
}

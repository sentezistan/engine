use base64::Engine;
use glam::{Mat4, Vec3};
use sentez_import::{ChannelProperty, FormatRegistry, ImportContext, ImportError, ImportedModel};

const UAL1: &[u8] = include_bytes!("../../../data/characters/default/UAL1_Standard.glb");

fn import(name: &str, bytes: &[u8]) -> Result<ImportedModel, ImportError> {
    FormatRegistry::embedded().import(name, bytes, &ImportContext::default())
}

fn mannequin() -> ImportedModel {
    import("UAL1_Standard.glb", UAL1).expect("UAL1 imports")
}

#[test]
fn ual1_has_the_documented_skeleton_mesh_and_animations() {
    let m = mannequin();
    assert_eq!(m.skins.len(), 1);
    assert_eq!(m.skins[0].joints.len(), 65);
    assert_eq!(m.clips.len(), 43);
    assert_eq!(m.meshes.len(), 1);
    assert_eq!(m.meshes[0].name, "Mannequin");
    assert_eq!(m.meshes[0].primitives.len(), 2);
    for name in [
        "Idle_Loop",
        "Walk_Loop",
        "Jog_Fwd_Loop",
        "Sprint_Loop",
        "Jump_Start",
        "Jump_Loop",
        "Jump_Land",
    ] {
        assert!(m.clip(name).is_some(), "{name}");
    }
    assert!(m.vertex_count() > 1000);
}

#[test]
fn ual1_bone_hierarchy_matches_the_retarget_table() {
    let m = mannequin();
    let table: toml::Value =
        toml::from_str(include_str!("../../../data/characters/default/rig.toml")).unwrap();
    let bones = table["bone"].as_array().unwrap();
    assert_eq!(bones.len(), 65);
    for b in bones {
        let name = b["name"].as_str().unwrap();
        let node = m
            .find_node(name)
            .unwrap_or_else(|| panic!("{name} missing in glb"));
        let parent = b["parent"].as_str().unwrap();
        let actual = m.nodes[node].parent.map(|p| m.nodes[p].name.as_str());
        if parent.is_empty() {
            assert!(!m.skins[0]
                .joints
                .contains(&actual.map_or(usize::MAX, |_| m.nodes[node].parent.unwrap())));
        } else {
            assert_eq!(actual, Some(parent), "{name}");
        }
    }
}

#[test]
fn ual1_vertices_are_skinned_with_normalised_weights() {
    let m = mannequin();
    for p in m.meshes.iter().flat_map(|m| &m.primitives) {
        assert!(p.is_skinned());
        assert!(p
            .weights
            .iter()
            .all(|w| (w.iter().sum::<f32>() - 1.0).abs() < 1e-3));
        assert!(p.joints.iter().flatten().all(|&j| (j as usize) < 65));
        assert_eq!(p.normals.len(), p.positions.len());
        assert_eq!(p.uvs.len(), p.positions.len());
    }
}

#[test]
fn rest_pose_joint_matrices_are_identity() {
    let m = mannequin();
    let rest: Vec<_> = m.nodes.iter().map(|n| n.local).collect();
    for (i, jm) in m.joint_matrices(0, &rest).iter().enumerate() {
        assert!(jm.abs_diff_eq(Mat4::IDENTITY, 2e-3), "joint {i}: {jm:?}");
    }
}

#[test]
fn animation_clips_move_bones_over_time() {
    let m = mannequin();
    let walk = m.clip("Walk_Loop").unwrap();
    assert!(
        walk.duration > 0.3 && walk.duration < 5.0,
        "{}",
        walk.duration
    );
    assert!(walk
        .channels
        .iter()
        .any(|c| c.property == ChannelProperty::Rotation));
    let (a, b) = (m.pose(walk, 0.0), m.pose(walk, walk.duration * 0.5));
    let foot = m.find_node("foot_l").unwrap();
    let moved = (m.joint_matrices(0, &a)
        [m.skins[0].joints.iter().position(|j| *j == foot).unwrap()]
    .to_cols_array()
    .iter()
    .zip(
        m.joint_matrices(0, &b)[m.skins[0].joints.iter().position(|j| *j == foot).unwrap()]
            .to_cols_array(),
    )
    .map(|(x, y)| (x - y).abs())
    .fold(0.0, f32::max))
        > 0.05;
    assert!(moved, "left foot must move between the two samples");
    for c in m.clips.iter().flat_map(|c| &c.channels) {
        assert!(c.sample(0.1).unwrap().is_finite());
    }
}

#[test]
fn every_truncation_of_a_real_glb_is_a_readable_error() {
    for cut in [0, 3, 12, 19, 200, 5000, UAL1.len() / 2, UAL1.len() - 1] {
        let err = import("x.glb", &UAL1[..cut]).expect_err("truncated file must fail");
        assert!(!err.to_string().is_empty());
    }
}

#[test]
fn garbage_is_rejected_without_panicking() {
    assert!(matches!(
        import("a.fbx", b"x"),
        Err(ImportError::UnsupportedFormat(_))
    ));
    assert!(matches!(
        import("noext", b"x"),
        Err(ImportError::UnsupportedFormat(_))
    ));
    for bad in [
        &b""[..],
        b"{\"asset\":",
        b"glTF\x02\0\0\0\xff\xff\xff\xff",
        &[0xff; 64][..],
    ] {
        assert!(import("a.glb", bad).is_err());
        assert!(import("a.gltf", bad).is_err());
    }
    let mut corrupt = UAL1.to_vec();
    for i in (30_000..corrupt.len()).step_by(997) {
        corrupt[i] ^= 0x5a;
    }
    let _ = import("c.glb", &corrupt);
    let mut json_broken = UAL1.to_vec();
    json_broken[40..80].fill(b'#');
    assert!(import("d.glb", &json_broken).is_err());
}

fn triangle_gltf(second_node_parent: bool) -> String {
    let mut buf = Vec::new();
    for v in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
        buf.extend(v.to_le_bytes());
    }
    for i in [0u16, 1, 2] {
        buf.extend(i.to_le_bytes());
    }
    let uri = base64::engine::general_purpose::STANDARD.encode(&buf);
    let nodes = if second_node_parent {
        r#"[{"name":"Root","translation":[0,2,0],"children":[1]},{"name":"Child","translation":[1,0,0],"scale":[2,2,2],"mesh":0}]"#
    } else {
        r#"[{"name":"Solo","mesh":0}]"#
    };
    format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":{nodes},
        "meshes":[{{"name":"Tri","primitives":[{{"attributes":{{"POSITION":0}},"indices":1,"material":0}}]}}],
        "materials":[{{"name":"Red","pbrMetallicRoughness":{{"baseColorFactor":[1,0,0,1]}}}}],
        "buffers":[{{"byteLength":42,"uri":"data:application/octet-stream;base64,{uri}"}}],
        "bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":6}}],
        "accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
                     {{"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}}]}}"#
    )
}

#[test]
fn gltf_uses_the_materials_declared_uv_set() {
    let json = triangle_gltf(false)
        .replace(r#""POSITION":0"#,r#""POSITION":0,"TEXCOORD_1":2"#)
        .replace(r#""type":"SCALAR"}"#,r#""type":"SCALAR"},{"bufferView":0,"componentType":5126,"count":3,"type":"VEC2"}"#)
        .replace(r#""materials":["#,r#""images":[{"uri":"data:image/png;base64,AQID"}],"textures":[{"source":0}],"materials":["#)
        .replace(r#""baseColorFactor":"#,r#""baseColorTexture":{"index":0,"texCoord":1},"baseColorFactor":"#);
    let model = import("tri.gltf", json.as_bytes()).unwrap();
    assert_eq!(model.meshes[0].primitives[0].uvs[1], [0., 1.]);
}

#[test]
fn gltf_pbr_channels_share_source_images() {
    let json = triangle_gltf(false).replace(
        r#""materials":["#,
        r#""images":[{"uri":"data:image/png;base64,AQID"}],"textures":[{"source":0}],"materials":["#,
    ).replace(
        r#""pbrMetallicRoughness":{"#,
        r#""normalTexture":{"index":0},"pbrMetallicRoughness":{"metallicRoughnessTexture":{"index":0},"#,
    );
    let model = import("tri.gltf", json.as_bytes()).unwrap();
    assert_eq!(model.textures.len(), 1);
    assert_eq!(model.materials[0].normal_texture, Some(0));
    assert_eq!(model.materials[0].metallic_roughness_texture, Some(0));
}

#[test]
fn gltf_hierarchy_transforms_material_and_generated_normals() {
    let m = import("tri.gltf", triangle_gltf(true).as_bytes()).unwrap();
    assert_eq!(m.roots, vec![0]);
    assert_eq!(m.nodes[1].parent, Some(0));
    let world = m.world_matrix(1).transform_point3(Vec3::ZERO);
    assert!(
        world.abs_diff_eq(Vec3::new(1.0, 2.0, 0.0), 1e-5),
        "{world:?}"
    );
    assert_eq!(m.materials[0].base_color, [1.0, 0.0, 0.0, 1.0]);
    let p = &m.meshes[0].primitives[0];
    assert_eq!(p.indices, vec![0, 1, 2]);
    assert!(
        p.normals.iter().all(|n| (n[2] - 1.0).abs() < 1e-5),
        "normals generated from winding"
    );
    assert_eq!(m.name, "tri");
}

#[test]
fn gltf_with_a_missing_external_buffer_names_the_file() {
    let json = triangle_gltf(false);
    let start = json.find("data:application").unwrap();
    let end = json[start..].find('"').unwrap() + start;
    let external = format!("{}mesh.bin{}", &json[..start], &json[end..]);
    let err = import("t.gltf", external.as_bytes()).unwrap_err();
    assert!(
        matches!(&err, ImportError::MissingResource(n) if n == "mesh.bin"),
        "{err}"
    );
    let resolver = |name: &str| {
        (name == "mesh.bin").then(|| {
            let mut b = Vec::new();
            for v in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
                b.extend(v.to_le_bytes());
            }
            for i in [0u16, 1, 2] {
                b.extend(i.to_le_bytes());
            }
            b
        })
    };
    let ctx = ImportContext {
        resolver: Some(&resolver),
    };
    let m = FormatRegistry::embedded()
        .import("t.gltf", external.as_bytes(), &ctx)
        .unwrap();
    assert_eq!(m.vertex_count(), 3);
}

const CUBE_OBJ: &str = "mtllib cube.mtl\no Cube\nv -1 -1 -1\nv 1 -1 -1\nv 1 1 -1\nv -1 1 -1\nv -1 -1 1\nv 1 -1 1\nv 1 1 1\nv -1 1 1\n\
vt 0 0\nvt 1 0\nvt 1 1\nvt 0 1\nusemtl Blue\n\
f 1/1 2/2 3/3 4/4\nf 5/1 8/4 7/3 6/2\nf 1/1 5/2 6/3 2/4\nf 2/1 6/2 7/3 3/4\nf 3/1 7/2 8/3 4/4\nf 5/1 1/2 4/3 8/4\n";

#[test]
fn obj_cube_with_quads_uvs_and_mtl_material() {
    let resolver = |n: &str| (n == "cube.mtl").then(|| b"newmtl Blue\nKd 0 0 1\nd 0.5\n".to_vec());
    let ctx = ImportContext {
        resolver: Some(&resolver),
    };
    let m = FormatRegistry::embedded()
        .import("cube.obj", CUBE_OBJ.as_bytes(), &ctx)
        .unwrap();
    let p = &m.meshes[0].primitives[0];
    assert_eq!(p.indices.len(), 6 * 2 * 3);
    assert_eq!(p.uvs.len(), p.positions.len());
    assert_eq!(m.materials[0].base_color, [0.0, 0.0, 1.0, 0.5]);
    assert_eq!(m.nodes[0].name, "Cube");
    assert!(p
        .normals
        .iter()
        .all(|n| (Vec3::from(*n).length() - 1.0).abs() < 1e-4));
}

#[test]
fn obj_negative_indices_groups_and_errors() {
    let two = "g A\nv 0 0 0\nv 1 0 0\nv 0 1 0\nf -3 -2 -1\ng B\nf 1 2 3\n";
    let m = import("two.obj", two.as_bytes()).unwrap();
    assert_eq!(m.meshes.len(), 2);
    assert_eq!(
        m.nodes.iter().map(|n| n.name.as_str()).collect::<Vec<_>>(),
        ["A", "B"]
    );
    for bad in [
        "v 0 0 0\nf 1 2 3\n",
        "v a b c\n",
        "v 0 0 0\nv 1 0 0\nf 1 2\n",
        "# nothing\n",
        "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 0 1 2\n",
    ] {
        let e = import("bad.obj", bad.as_bytes()).unwrap_err();
        assert!(
            e.to_string().starts_with("Malformed OBJ file") || e.to_string().contains("OBJ"),
            "{e}"
        );
    }
    assert!(import("bin.obj", &[0xff, 0xfe, 0x00]).is_err());
}

#[test]
fn registry_is_data_driven() {
    let r = FormatRegistry::embedded();
    let mut ext: Vec<_> = r.extensions().collect();
    ext.sort_unstable();
    assert_eq!(ext, ["glb", "gltf", "obj"]);
    assert!(FormatRegistry::from_toml("[[format]]\nid=\"x\"\nlabel=\"x\"\nextensions=[\"x\"]\nimporter=\"nope\"\n[limits]\nmax_file_bytes=1\nmax_vertices=1\nmax_nodes=1\n[names]\nmesh=\"m\"\nnode_prefix=\"n\"\nmaterial=\"m\"\ntexture=\"t\"\nskin=\"s\"\nanimation=\"a\"\n").is_err_and(|e| e.contains("unknown importer")));
    let tiny = FormatRegistry::from_toml(
        &std::fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/config/engine/import_formats.toml"
        ))
        .unwrap()
        .replace("268435456", "1000"),
    )
    .unwrap();
    assert!(matches!(
        tiny.import("a.glb", UAL1, &ImportContext::default()),
        Err(ImportError::TooLarge { .. })
    ));
}

#[test]
fn gltf_node_cycles_are_rejected() {
    for nodes in [
        r#"[{"children":[0]}]"#,
        r#"[{"children":[1]},{"children":[0]}]"#,
        r#"[{},{"children":[2]},{"children":[1]}]"#,
    ] {
        let json = format!(r#"{{"asset":{{"version":"2.0"}},"nodes":{nodes}}}"#);
        let result = import("loop.gltf", json.as_bytes());
        assert!(
            matches!(result, Err(ImportError::Malformed { .. })),
            "{nodes}: {result:?}"
        );
    }
}

#[test]
fn obj_accepts_one_component_texture_coordinates() {
    let m = import(
        "u.obj",
        b"v 0 0 0\nv 1 0 0\nv 0 1 0\nvt 0.5\nf 1/1 2/1 3/1\n",
    )
    .unwrap();
    assert_eq!(m.meshes[0].primitives[0].uvs[0], [0.5, 1.0]);
}

#[test]
fn obj_rejects_short_and_non_finite_vectors() {
    let face = "v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n";
    for bad in ["v 1 2", "vn 0 1", "vn nan 0 0", "vt inf 0"] {
        let text = format!("{bad}\n{face}");
        let result = import("bad.obj", text.as_bytes());
        assert!(
            matches!(result, Err(ImportError::Malformed { .. })),
            "{bad}: {result:?}"
        );
    }
}

#[test]
fn obj_corners_without_a_normal_get_a_face_normal() {
    let text = b"v 0 0 0\nv 1 0 0\nv 0 1 0\nv 0 0 1\nvn 0 0 1\nf 1//1 2//1 3//1\nf 1 3 4\n";
    let m = import("mixed.obj", text).unwrap();
    let p = &m.meshes[0].primitives[0];
    let corner = p.indices[5] as usize;
    assert_eq!(p.positions[corner], [0.0, 0.0, 1.0]);
    assert_eq!(p.normals[corner], [1.0, 0.0, 0.0]);
    assert_eq!(p.normals[p.indices[0] as usize], [0.0, 0.0, 1.0]);
}

#[test]
fn obj_backslash_continues_a_line() {
    let m = import("long.obj", b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 \\\n3\n").unwrap();
    assert_eq!(m.meshes[0].primitives[0].indices.len(), 3);
}

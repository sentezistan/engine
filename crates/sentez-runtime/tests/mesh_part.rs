use sentez_dom::DataModel;
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::{names as n, EnumValue, Variant, Vector3};
use std::{cell::RefCell, rc::Rc};

#[test]
fn over_budget_precise_mesh_keeps_separate_shells_and_valid_triangles() {
    use std::fmt::Write;
    let root = tempfile::tempdir().unwrap();
    let mut obj = String::new();
    // Almost coincident copies exceed both budgets until spatial clustering.
    for copy in 0..12 {
        for side in 0..2 {
            let base = (copy * 2 + side) * 4;
            let x = side as f32 * 3. + copy as f32 * 0.00001;
            for (dx, y, z) in [(0., 0, 0), (1., 0, 0), (0., 1, 0), (0., 0, 1)] {
                writeln!(obj, "v {} {y} {z}", x + dx).unwrap();
            }
            for [a, b, c] in [[1, 3, 2], [1, 2, 4], [1, 4, 3], [2, 3, 4]] {
                writeln!(obj, "f {} {} {}", base + a, base + b, base + c).unwrap();
            }
        }
    }
    std::fs::write(root.path().join("shells.obj"), obj).unwrap();
    let mesh = sentez_render::mesh_collision_points(
        root.path(),
        "project://shells.obj",
        Vector3::new(4., 1., 1.),
        8,
        24,
    )
    .unwrap();
    assert_eq!(mesh.vertices.len(), 8);
    assert_eq!(mesh.indices.len(), 24);
    let (faces, remainder) = mesh.indices.as_chunks::<3>();
    assert!(remainder.is_empty());
    for face in faces {
        let left = mesh.vertices[face[0] as usize].x < 0.;
        assert!(face
            .iter()
            .all(|&i| (mesh.vertices[i as usize].x < 0.) == left));
    }
}

#[test]
fn precise_decomposition_preserves_a_gap_and_dense_meshes_keep_extents() {
    use std::fmt::Write;
    let mut obj = String::new();
    for (offset, center) in [(0, -2), (8, 2)] {
        for z in [-1, 1] {
            for y in [-1, 1] {
                for x in [-1, 1] {
                    writeln!(obj, "v {} {y} {z}", center + x).unwrap();
                }
            }
        }
        for [a, b, c, d] in [
            [1, 3, 4, 2],
            [5, 6, 8, 7],
            [1, 2, 6, 5],
            [3, 7, 8, 4],
            [1, 5, 7, 3],
            [2, 4, 8, 6],
        ] {
            writeln!(
                obj,
                "f {} {} {} {}",
                a + offset,
                b + offset,
                c + offset,
                d + offset
            )
            .unwrap();
        }
    }
    let root = tempfile::tempdir().unwrap();
    std::fs::write(root.path().join("pair.obj"), obj).unwrap();
    let content = "project://pair.obj";
    let size = Vector3::new(6., 2., 2.);
    let compact =
        sentez_render::mesh_collision_points(root.path(), content, size, 16, 128).unwrap();
    assert_eq!(compact.vertices.len(), 16);
    assert_eq!(compact.indices.len(), 72);
    assert!(compact.indices.iter().all(|&i| i < 16));
    let sampled = sentez_render::mesh_collision_points(root.path(), content, size, 8, 128).unwrap();
    assert!(sampled.indices.is_empty() && sampled.vertices.len() <= 8);
    for x in [-3., 3.] {
        assert!(sampled.vertices.iter().any(|v| (v.x - x).abs() < 0.001));
    }
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(n::Workspace).unwrap();
    let part = dm.create(n::MeshPart).unwrap();
    dm.set_property(part, n::MeshId, Variant::Content(content.into()))
        .unwrap();
    dm.set_property(part, n::Size, Variant::Vector3(size))
        .unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    let dm = Rc::new(RefCell::new(dm));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).unwrap();
    sentez_runtime::install_mesh_assets(&rt, Some(root.path().to_owned()));
    for mode in ["Hull", "PreciseConvexDecomposition", "Hull"] {
        let value = dm
            .borrow()
            .db()
            .enum_info(n::CollisionFidelity)
            .unwrap()
            .by_name(mode)
            .unwrap()
            .value;
        dm.borrow_mut()
            .set_property(
                part,
                n::CollisionFidelity,
                Variant::Enum(EnumValue::new(n::CollisionFidelity, value)),
            )
            .unwrap();
        rt.run_source(r#"
            local p = workspace:FindFirstChildOfClass("MeshPart")
            local function hit(x)
                return workspace:Raycast(p.Position + Vector3.new(x,5,0),Vector3.new(0,-10,0)) ~= nil
            end
            print(hit(0),hit(2),p:GetMass() > 14)
        "#,"gap",None).unwrap();
    }
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(
        lines,
        ["true true true", "false true false", "true true true"]
    );
}

#[test]
fn a_rigid_project_mesh_shares_collision_and_mass_between_queries() {
    let root = tempfile::tempdir().unwrap();
    std::fs::write(
        root.path().join("corner.obj"),
        "v -1 -1 -1\nv 1 -1 -1\nv -1 1 -1\nv -1 -1 1\nf 1 3 2\nf 1 2 4\nf 1 4 3\nf 2 3 4\n",
    )
    .unwrap();
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(n::Workspace).unwrap();
    let part = dm.create(n::MeshPart).unwrap();
    dm.set_property(part, n::Name, Variant::String("Corner".into()))
        .unwrap();
    dm.set_property(part, n::Size, Variant::Vector3(Vector3::new(2., 2., 2.)))
        .unwrap();
    dm.set_property(
        part,
        n::MeshId,
        Variant::Content("project://corner.obj".into()),
    )
    .unwrap();
    dm.set_parent(part, Some(ws)).unwrap();
    let dm = Rc::new(RefCell::new(dm));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).unwrap();
    sentez_runtime::install_mesh_assets(&rt, Some(root.path().to_owned()));
    for mode in ["Hull", "Box", "Hull"] {
        let value = dm
            .borrow()
            .db()
            .enum_info(n::CollisionFidelity)
            .unwrap()
            .by_name(mode)
            .unwrap()
            .value;
        dm.borrow_mut()
            .set_property(
                part,
                n::CollisionFidelity,
                Variant::Enum(EnumValue::new(n::CollisionFidelity, value)),
            )
            .unwrap();
        rt.run_source(
            r#"
            local p = workspace.Corner
            assert(math.abs(p.Mass - p:GetMass()) < 0.001)
            local center = p.CenterOfMass
            assert(math.abs(center.X) < 0.001 or math.abs(math.abs(center.X) - 0.5) < 0.001)
            assert((p.AssemblyCenterOfMass - p.CFrame:PointToWorldSpace(center)).Magnitude < 0.001)
            local hit = workspace:Raycast(p.Position + Vector3.new(0.8,3,0.8),Vector3.new(0,-6,0))
            assert((hit ~= nil) == (math.abs(center.X) < 0.001))
            print(hit ~= nil, p:GetMass() > 2)
        "#,
            "mesh",
            None,
        )
        .unwrap();
    }
    let lines: Vec<_> = log.lines().into_iter().map(|line| line.text).collect();
    assert_eq!(lines, ["false false", "true true", "false false"]);
}

use sentez_dom::DataModel;
use sentez_luau::{LuauRuntime, OutputLog, RunMode};
use sentez_types::{names as n, EnumValue, Variant, Vector3};
use std::{cell::RefCell, rc::Rc};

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
            local hit = workspace:Raycast(p.Position + Vector3.new(0.8,3,0.8),Vector3.new(0,-6,0))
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

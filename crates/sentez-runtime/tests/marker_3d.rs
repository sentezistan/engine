use sentez_project::{place, templates};
use sentez_runtime::Game;

#[test]
fn nested_marker_keeps_local_and_world_coordinates_after_reload() {
    let template = templates::visible().remove(0);
    let dm = templates::instantiate(sentez_reflection::embedded(), &template).unwrap();
    let game = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    game.runtime
        .run_source(
            r#"
            local root = Instance.new("Marker3D")
            root.Name = "Route"
            root.CFrame = CFrame.new(10, 0, 0)
            root.Parent = workspace
            local point = Instance.new("Marker3D")
            point.Name = "Target"
            point.Position = Vector3.new(2, 3, 4)
            point.Parent = root
            "#,
            "create",
            None,
        )
        .unwrap();
    let saved = place::to_json(&game.dm.borrow()).unwrap();
    let restored = Game::from_json(&saved).unwrap();
    restored
        .runtime
        .run_source(
            r#"
            local point = workspace.Route.Target
            assert(point.Position == Vector3.new(2, 3, 4))
            assert(point.WorldPosition == Vector3.new(12, 3, 4))
            assert(not point:IsA("BasePart"))
            "#,
            "verify",
            None,
        )
        .unwrap();
}

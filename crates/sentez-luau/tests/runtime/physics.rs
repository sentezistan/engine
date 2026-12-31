use super::*;

#[test]
fn capsule_sweep_reports_travel_and_support_without_moving_parts() {
    let (runtime, _) = rt();
    let script = r#"
        local function block(pos, size)
            local part = Instance.new("Part")
            part.Anchored, part.Size, part.Position = true, size, pos
            part.Parent = workspace
            return part
        end
        local ground = block(Vector3.new(0, 0, 0), Vector3.new(30, 2, 30))
        local wall = block(Vector3.new(4, 3, 0), Vector3.new(2, 8, 8))
        local origin = Vector3.new(0, 3, 0)
        local delta = Vector3.new(6, 0, 0)
        local settings = {width=1, height=2, clearance=2, maxSlopeAngle=45, skin=0.1}
        assert(type(workspace.SweepCapsule) == "function")
        local move, hit = workspace:SweepCapsule(origin, delta, settings)
        assert(math.abs(move.X - 2.4) < 0.001)
        assert(hit.Instance == ground and wall.Position.X == 4)
        local filter = RaycastParams.new()
        filter.FilterType = Enum.RaycastFilterType.Exclude
        filter.FilterDescendantsInstances = {ground, wall}
        local free, none = workspace:SweepCapsule(origin, delta, settings, filter)
        assert(free.X == 6 and none == nil)
    "#;
    runtime.run_source(script, "sweep", None).unwrap();
}

#[test]
fn capsule_sweep_rejects_invalid_geometry_and_filters() {
    let (runtime, _) = rt();
    let script = r#"
        local zero = Vector3.new(0, 0, 0)
        local settings = {width=1, height=2, clearance=2, maxSlopeAngle=45}
        local function sweep(delta, params)
            return workspace:SweepCapsule(zero, delta, settings, params)
        end
        assert(not pcall(sweep, Vector3.new(0, 1, 0)))
        assert(not pcall(sweep, zero, {}))
        settings.maxSlopeAngle = 90
        assert(pcall(sweep, zero))
        settings.maxSlopeAngle = 91
        local ok, message = pcall(sweep, zero)
        assert(not ok and string.find(message, "maxSlopeAngle", 1, true))
        settings.maxSlopeAngle = 45
        settings.width = 3
        assert(not pcall(sweep, zero))
        settings.width = 0/0
        assert(not pcall(sweep, zero))
    "#;
    runtime.run_source(script, "invalid sweep", None).unwrap();
}

#[test]
pub(super) fn physics_raycast_touched_and_gravity() {
    let out = run(r#"
        local floor = Instance.new("Part")
        floor.Anchored = true
        floor.Size = Vector3.new(60, 2, 60)
        floor.Parent = workspace
        local brick = Instance.new("Part")
        brick.Position = Vector3.new(0, 10, 0)
        brick.Size = Vector3.new(4, 2, 4)
        brick.Parent = workspace
        local touched = 0
        brick.Touched:Connect(function(other) if other == floor then touched += 1 end end)
        local params = RaycastParams.new()
        params.FilterDescendantsInstances = {brick}
        params.FilterType = Enum.RaycastFilterType.Exclude
        local r = workspace:Raycast(Vector3.new(0, 50, 0), Vector3.new(0, -100, 0), params)
        print(r.Instance == floor, r.Position.Y, r.Distance, typeof(r), r.Normal.Y, r.Material)
        task.wait(1.5)
        print(touched >= 1, math.abs(brick.Position.Y - 2) < 0.2, brick:GetMass() > 0)
        print(#workspace:GetPartBoundsInBox(CFrame.new(0, 2, 0), Vector3.new(2, 2, 2)))
        print(typeof(RaycastParams.new()), typeof(OverlapParams.new()), PhysicalProperties.new(1, 0.5, 0.2).Friction)
        local ok, err = pcall(function() workspace:Raycast(1, 2) end)
        print(ok, err)
    "#);
    assert_eq!(out[0], "true 1 49 RaycastResult 1 Enum.Material.Plastic");
    assert_eq!(out[1], "true true true");
    assert_eq!(out[2], "2");
    assert_eq!(out[3], "RaycastParams OverlapParams 0.5");
    assert!(
        out[4].starts_with("false")
            && out[4].contains("invalid argument #1 to 'Raycast' (Vector3 expected, got number)"),
        "{}",
        out[4]
    );
}

#[test]
pub(super) fn physics_groups_and_custom_properties() {
    let out = run(r#"
        local PS = game:GetService("PhysicsService")
        PS:RegisterCollisionGroup("Ghosts")
        PS:CollisionGroupSetCollidable("Ghosts", "Default", false)
        print(PS:IsCollisionGroupRegistered("Ghosts"), PS:CollisionGroupsAreCollidable("Ghosts", "Default"), PS:GetMaxCollisionGroups())
        print(pcall(function() PS:RegisterCollisionGroup("Ghosts") end))
        local p = Instance.new("Part")
        p.CustomPhysicalProperties = PhysicalProperties.new(2, 0.5, 0.75)
        print(p.CustomPhysicalProperties.Density, p.CustomPhysicalProperties.Elasticity)
        p.Parent = workspace
        p.Anchored = true
        print(p:IsGrounded(), p:GetPivot().Position == p.Position)
        p:PivotTo(CFrame.new(0, 7, 0))
        print(p.Position.Y)
    "#);
    assert_eq!(out[0], "true false 32");
    assert!(
        out[1].contains("Ghosts is already a registered collision group."),
        "{}",
        out[1]
    );
    assert_eq!(out[2], "2 0.75");
    assert_eq!(out[3], "true true");
    assert_eq!(out[4], "7");
}

#[test]
pub(super) fn model_http_render_step_and_property_reset() {
    let out = run(r#"
        local m = Instance.new("Model"); m.Parent = workspace
        local a = Instance.new("Part"); a.Size = Vector3.new(2, 2, 2); a.Position = Vector3.new(0, 1, 0); a.Anchored = true; a.Parent = m
        local b = Instance.new("Part"); b.Size = Vector3.new(2, 2, 2); b.Position = Vector3.new(10, 1, 0); b.Anchored = true; b.Parent = m
        local cf, size = m:GetBoundingBox()
        print(cf.Position, size, m:GetExtentsSize() == size)
        m:MoveTo(Vector3.new(0, 5, 0))
        print(a.Position, b.Position)
        m:TranslateBy(Vector3.new(0, 1, 0))
        print(a.Position.Y)
        local HS = game:GetService("HttpService")
        print(HS:JSONEncode({a = 1, b = {1, 2, 3}, c = "x"}))
        local d = HS:JSONDecode('{"x":[1,2,{"y":true}],"n":null,"s":"hi"}')
        print(d.x[3].y, d.s, #d.x, d.n)
        print(HS:UrlEncode("a b&c/\u{fc}"), #HS:GenerateGUID(false), HS:GenerateGUID(true):sub(1, 1))
        print(pcall(function() return HS:JSONDecode("{bad") end))
        print(pcall(function() return HS:GetAsync("http://example.invalid") end))
        local rs = game:GetService("RunService")
        local n = 0
        rs:BindToRenderStep("t", 100, function(dt) n += 1 end)
        task.wait(0.5)
        rs:UnbindFromRenderStep("t")
        local after = n
        task.wait(0.2)
        print(n > 10, n == after)
        local part = Instance.new("Part")
        print(part:IsPropertyModified("Anchored"))
        part.Anchored = true
        print(part:IsPropertyModified("Anchored"))
        part:ResetPropertyToDefault("Anchored")
        print(part.Anchored, workspace:FindFirstDescendant("nope"), m:FindFirstDescendant(a.Name) ~= nil, part:GetActor())
    "#);
    assert_eq!(out[0], "5, 1, 0 12, 2, 2 true");
    assert_eq!(
        out[1],
        "0, 5, 0 10, 5, 0"
            .replace("0, 5, 0 10", "-5, 5, 0 5")
            .as_str()
    );
    assert_eq!(out[2], "6");
    assert_eq!(out[3], r#"{"a":1,"b":[1,2,3],"c":"x"}"#);
    assert_eq!(out[4], "true hi 3 nil");
    assert_eq!(out[5], "a%20b%26c%2F%C3%BC 36 {");
    assert!(
        out[6].starts_with("false") && out[6].contains("Can't parse JSON"),
        "{}",
        out[6]
    );
    assert!(
        out[7].contains("Http requests are not enabled. Enable via game settings"),
        "{}",
        out[7]
    );
    assert_eq!(out[8], "true true");
    assert_eq!(out[9], "false");
    assert_eq!(out[10], "true");
    assert_eq!(out[11], "false nil true nil");
}

#[test]
pub(super) fn collision_groups_saved_in_the_place_are_loaded_into_play() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mut groups = sentez_physics::CollisionGroups::new("Default", 32);
    groups.register("Props").unwrap();
    groups.register("Enemies").unwrap();
    groups.set_collidable("Props", "Enemies", false).unwrap();
    dm.set_metadata("collision_groups", Some(groups.to_data()));
    let log = OutputLog::default();
    let rt = LuauRuntime::new(Rc::new(RefCell::new(dm)), log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
        local ps = game:GetService("PhysicsService")
        print(ps:IsCollisionGroupRegistered("Props"), ps:CollisionGroupsAreCollidable("Props", "Enemies"))
    "#,
        "test",
        None,
    )
    .ok();
    let out: Vec<_> = log.lines().into_iter().map(|l| l.text).collect();
    assert_eq!(out[0], "true false", "{out:?}");
}

#[test]
fn legacy_model_methods_use_primary_frame_without_pivot_offset() {
    let (runtime, _) = rt();
    runtime
        .run_source(
            r#"
local group=Instance.new("Model")
local root=Instance.new("Part")
root.Parent=group
local child=Instance.new("Part")
child.Parent=group
local target=CFrame.new(4, 7, 2)
local function missing()
    local read, why=pcall(function() return group:GetPrimaryPartCFrame() end)
    assert(not read and string.find(why, "no PrimaryPart", 1, true))
    assert(not pcall(function() group:SetPrimaryPartCFrame(target) end))
end
missing()
group.PrimaryPart=root
root.PivotOffset=CFrame.new(0, 5, 0)
root.CFrame=CFrame.Angles(0, math.pi/2, 0)
child.CFrame=root.CFrame*CFrame.new(3,0,0)
group:SetPrimaryPartCFrame(target)
assert(group:GetPrimaryPartCFrame()==target and root.CFrame==target)
assert((child.Position-Vector3.new(7,7,2)).Magnitude<0.001)
assert(group:GetPivot()==target*root.PivotOffset)
root:Destroy()
missing()
"#,
            "primary",
            None,
        )
        .unwrap();
}

/// Roblox keeps every binding made under a name and `UnbindFromRenderStep` removes them all, so a
/// respawned character script binding the same name again must not error.
#[test]
pub(super) fn render_step_names_may_be_bound_again() {
    let out = run(r#"
        local rs = game:GetService("RunService")
        local first, second = 0, 0
        rs:BindToRenderStep("camera", 100, function() first += 1 end)
        rs:BindToRenderStep("camera", 100, function() second += 1 end)
        task.wait(0.1)
        print(first > 0, first == second)
        rs:UnbindFromRenderStep("camera")
        local stopped = { first, second }
        task.wait(0.1)
        print(first == stopped[1], second == stopped[2])
    "#);
    assert_eq!(out, ["true true", "true true"]);
}

/// Camera-relative movement follows the camera's heading; its pitch must not slow the character.
#[test]
pub(super) fn humanoid_relative_move_keeps_full_speed_under_a_pitched_camera() {
    let out = run(r#"
        local cam = Instance.new("Camera"); cam.Parent = workspace; workspace.CurrentCamera = cam
        local h = Instance.new("Humanoid"); h.Parent = workspace
        local function show(v)
            local d = h.MoveDirection
            print((d - v).Magnitude < 1e-4 or d)
        end
        for _, pitch in { 0, -60, -90, 45 } do
            cam.CFrame = CFrame.Angles(0, math.rad(90), 0) * CFrame.Angles(math.rad(pitch), 0, 0)
            h:Move(Vector3.new(0, 0, -1), true); show(Vector3.new(-1, 0, 0))
            h:Move(Vector3.new(0.5, 0, 0), true); show(Vector3.new(0, 0, -0.5))
        end
    "#);
    assert_eq!(out, ["true"; 8]);
}

#[test]
fn rename_preserves_group_membership_even_before_parenting() {
    let out = run(r#"
        local ps = game:GetService("PhysicsService")
        ps:RegisterCollisionGroup("Old")
        local p = Instance.new("Part")
        p.CollisionGroup = "Old"
        ps:RenameCollisionGroup("Old", "New")
        print(p.CollisionGroup)
    "#);
    assert_eq!(out[0], "New");
}

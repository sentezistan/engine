use super::*;

#[test]
pub(super) fn print_and_datatypes() {
    let out = run(r#"
        local v = Vector3.new(1, 2, 3) + Vector3.new(1, 1, 1) * 2
        print(v, typeof(v), v.Magnitude > 0)
        print(Color3.fromRGB(255, 0, 0).R, typeof(CFrame.new(0, 5, 0)))
        print(Enum.Material.Plastic, Enum.Material.Plastic == Enum.Material.Plastic)
        print(UDim2.new(0.5, 10, 1, 0).X.Offset)
    "#);
    assert_eq!(out[0], "3, 4, 5 Vector3 true");
    assert_eq!(out[1], "1 CFrame");
    assert_eq!(out[2], "Enum.Material.Plastic true");
    assert_eq!(out[3], "10");
}

#[test]
pub(super) fn instances_properties_and_hierarchy() {
    let out = run(r#"
        local part = Instance.new("Part")
        part.Name = "Brick"
        part.Anchored = true
        part.Size = Vector3.new(4, 1, 2)
        part.Material = Enum.Material.Wood
        part.Parent = workspace
        print(workspace.Brick.Size, workspace:FindFirstChild("Brick") == part, part.Anchored)
        print(part.Material, part:IsA("BasePart"), part.ClassName, part:GetFullName())
        print(#workspace:GetChildren() >= 1, game:GetService("Workspace") == workspace)
        local ok, err = pcall(function() part.Anchored = "yes" end)
        print(ok, err)
        part:Destroy()
        print(workspace:FindFirstChild("Brick"))
    "#);
    assert_eq!(out[0], "4, 1, 2 true true");
    assert_eq!(out[1], "Enum.Material.Wood true Part Workspace.Brick");
    assert_eq!(out[2], "true true");
    assert!(out[3].starts_with("false"), "{:?}", out[3]);
    assert_eq!(out[4], "nil");
}

#[test]
pub(super) fn task_scheduler_and_signals() {
    let out = run(r#"
        local order = {}
        task.spawn(function() task.wait(0.5); print("waited") end)
        task.delay(0.25, function() print("delay") end)
        local folder = Instance.new("Folder")
        folder.Parent = workspace
        folder.ChildAdded:Connect(function(c) print("added", c.Name) end)
        local p = Instance.new("Part"); p.Name = "Late"; p.Parent = folder
        local be = Instance.new("BindableEvent")
        be.Event:Connect(function(a, b) print("event", a, b) end)
        be:Fire(1, "x")
        task.spawn(function() print("signal wait ->", be.Event:Wait()) end)
        task.wait(0.1)
        be:Fire("go")
        print("main done")
    "#);
    assert!(out.contains(&"added Late".to_string()), "{out:?}");
    assert!(out.contains(&"event 1 x".to_string()), "{out:?}");
    assert!(out.contains(&"signal wait -> go".to_string()), "{out:?}");
    let delay = out.iter().position(|l| l == "delay").unwrap();
    let waited = out.iter().position(|l| l == "waited").unwrap();
    assert!(delay < waited);
}

#[test]
pub(super) fn errors_reach_output_with_error_kind() {
    let (rt, log) = rt();
    let _ = rt.run_source("local x = nil; x.y = 1", "bad", None);
    let _ = rt.run_source("error('boom')", "bad2", None);
    let errors: Vec<_> = log
        .lines()
        .into_iter()
        .filter(|l| l.kind == LogKind::Error)
        .collect();
    assert_eq!(errors.len(), 2);
    assert!(errors[1].text.contains("boom"));
}

#[test]
pub(super) fn unimplemented_api_fails_loudly() {
    let out = run(r#"
        local ok, err = pcall(function() workspace:GetAwakeRootParts() end)
        print(ok, err)
    "#);
    assert!(out[0].contains("not implemented"), "{out:?}");
}

#[test]
pub(super) fn module_scripts_and_wait_for_child() {
    let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
    {
        let mut d = dm.borrow_mut();
        let rs = d.get_service("ReplicatedStorage").unwrap();
        let m = d.create("ModuleScript").unwrap();
        d.set_property(m, "Name", sentez_types::Variant::String("Util".into()))
            .unwrap();
        d.set_property(
            m,
            "Source",
            sentez_types::Variant::String("return { answer = 42 }".into()),
        )
        .unwrap();
        d.set_parent(m, Some(rs)).unwrap();
    }
    let log = OutputLog::default();
    let rt = LuauRuntime::new(dm, log.clone(), RunMode::Play).unwrap();
    rt.run_source(
        r#"
        local rs = game:GetService("ReplicatedStorage")
        print(require(rs:WaitForChild("Util")).answer)
    "#,
        "main",
        None,
    )
    .unwrap();
    rt.step(0.016);
    let out: Vec<String> = log.lines().into_iter().map(|l| l.text).collect();
    assert_eq!(out, vec!["42"]);
}

#[test]
pub(super) fn coverage_report_counts_implemented_members() {
    let r = sentez_luau::coverage_report();
    assert!(r.implemented_functions >= 25, "{}", r.implemented_functions);
    let db = sentez_reflection::embedded();
    let mut total = 0;
    let mut implemented = 0;
    for class in db.classes() {
        let mut expected: Vec<_> = class
            .members
            .iter()
            .filter(|m| {
                matches!(m.kind, sentez_reflection::MemberKind::Function { .. })
                    && m.is_scriptable()
                    && !m.has_tag(sentez_types::names::Deprecated)
            })
            .map(|m| m.name.as_str())
            .collect();
        expected.sort_unstable();
        total += expected.len();
        let mut reported = Vec::new();
        if let Some(entry) = r.by_class.get(&class.name) {
            implemented += entry.implemented.len();
            reported.extend(
                entry
                    .implemented
                    .iter()
                    .chain(&entry.missing)
                    .map(String::as_str),
            );
        }
        reported.sort_unstable();
        assert_eq!(reported, expected, "{}", class.name);
    }
    assert!(r.by_class.keys().all(|name| db.class(name).is_some()));
    assert_eq!(r.total_functions, total);
    assert_eq!(r.implemented_functions, implemented);
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"FindFirstChild".to_string()));
    assert!(r.by_class["Instance"]
        .implemented
        .contains(&"WaitForChild".to_string()));
}

#[test]
pub(super) fn vector_cframe_color_print_like_roblox() {
    let out = run(r#"
        print(Vector3.new(0.1, 0.2, 0.3) * 3)
        print(Vector3.new(1/3, 2, -0.5))
        print(Vector2.new(0.1, 1e-5))
        print(CFrame.new(1, 2, 3))
        print(CFrame.Angles(0, math.rad(90), 0))
        print(Color3.new(0.1, 0.5, 1))
        print(tostring(Vector3.new(1234567, 0, 0)))
        print(string.format("%g %g", 0.1, 100000), 0.1 + 0.2, 1/3, 1e15, 10/2)
    "#);
    assert_eq!(out[0], "0.3, 0.6, 0.9");
    assert_eq!(out[1], "0.333333, 2, -0.5");
    assert_eq!(out[2], "0.1, 1e-05");
    assert_eq!(out[3], "1, 2, 3, 1, 0, 0, 0, 1, 0, 0, 0, 1");
    assert_eq!(
        out[4],
        "0, 0, 0, -4.37114e-08, 0, 1, 0, 1, 0, -1, 0, -4.37114e-08"
    );
    assert_eq!(out[5], "0.1, 0.5, 1");
    assert_eq!(out[6], "1.23457e+06, 0, 0");
    assert_eq!(
        out[7],
        "0.1 100000 0.30000000000000004 0.3333333333333333 1000000000000000 5"
    );
}

#[test]
pub(super) fn uncaught_errors_use_roblox_format() {
    let (rt, log) = rt();
    let _ = rt.run_source("local t = nil\n\nt.x = 1", "Workspace.Script", None);
    let _ = rt.run_source("error('boom')", "Workspace.Other", None);
    let _ = rt.run_source("local = 1", "Workspace.Syntax", None);
    let texts: Vec<_> = log
        .lines()
        .into_iter()
        .filter(|l| l.kind == LogKind::Error)
        .map(|l| l.text)
        .collect();
    assert!(texts[0].starts_with("Workspace.Script:3: "), "{texts:?}");
    assert_eq!(texts[1], "Workspace.Other:1: boom");
    assert!(texts[2].starts_with("Workspace.Syntax:1: "), "{texts:?}");
    for t in &texts {
        assert!(!t.contains("runtime error"), "{t}");
        assert!(!t.contains("stack traceback"), "{t}");
    }
}

#[test]
pub(super) fn errors_caught_by_pcall_have_no_rust_prefix_either() {
    let out = run(r#"
        local ok, e1 = pcall(function() error("plain") end)
        local ok2, e2 = pcall(function() local x = nil; return x.y end)
        local ok3, e3 = pcall(function() Instance.new("Part").Anchored = "yes" end)
        local ok4, e4 = pcall(function() error({code = 1}) end)
        print(e1)
        print(e2)
        print(e3)
        print(typeof(e4), e4.code)
    "#);
    assert_eq!(out[0], "test:2: plain");
    assert!(
        out[1].starts_with("test:3: attempt to index nil with 'y'"),
        "{}",
        out[1]
    );
    assert!(!out[2].contains("runtime error"), "{}", out[2]);
    assert!(!out[2].contains("traceback"), "{}", out[2]);
    assert_eq!(out[3], "table 1");
}

#[test]
pub(super) fn module_return_count_is_checked_and_failures_are_not_cached() {
    let out = run(r#"
        local function module(name, src)
            local m = Instance.new("ModuleScript")
            m.Name = name
            m.Source = src
            m.Parent = game:GetService("ReplicatedStorage")
            return m
        end
        local function try(name, src)
            local ok, res = pcall(require, module(name, src))
            print(name, ok, ok and tostring(res) or (string.find(res, "exactly one", 1, true) ~= nil))
        end
        try("none", "")
        try("isnil", "return nil")
        try("isfalse", "return false")
        try("one", "return 1")
        try("two", "return 1, 2")
        local bad = module("bad", "_G.bad = (_G.bad or 0) + 1 return 1, 2")
        pcall(require, bad)
        pcall(require, bad)
        local good = module("good", "_G.good = (_G.good or 0) + 1 return 1")
        require(good)
        require(good)
        print("runs", _G.bad, _G.good)
        local folder = Instance.new("Folder")
        folder.Parent = game:GetService("ReplicatedStorage")
        local a = module("A", "return require(script.Parent.B)")
        local b = module("B", "return require(script.Parent.A)")
        a.Parent, b.Parent = folder, folder
        local ok, err = pcall(require, a)
        print("cycle", ok, string.find(err, "recursively", 1, true) ~= nil)
    "#);
    assert_eq!(
        out,
        [
            "none false true",
            "isnil false true",
            "isfalse true false",
            "one true 1",
            "two false true",
            "runs 2 1",
            "cycle false true",
        ]
    );
}

#[test]
pub(super) fn descendant_events_use_the_ancestors_of_the_moment_of_change() {
    let out = run(r#"
        local a, b, m, c = Instance.new("Folder"), Instance.new("Folder"), Instance.new("Model"), Instance.new("Part")
        a.Name, b.Name, m.Name, c.Name = "A", "B", "M", "C"
        a.Parent, b.Parent = workspace, workspace
        local seen = {}
        for _, f in {a, b} do
            f.DescendantAdded:Connect(function(d) table.insert(seen, f.Name .. "+" .. d.Name) end)
            f.DescendantRemoving:Connect(function(d) table.insert(seen, f.Name .. "-" .. d.Name) end)
        end
        m.Parent = a
        c.Parent = m
        m.Parent = b
        task.wait(0.2)
        table.sort(seen)
        print(table.concat(seen, " "))
    "#);
    assert_eq!(out, ["A+C A+M A-C A-M B+C B+M"]);
}

#[test]
pub(super) fn cframe_intrinsic_rotation_orders_and_singularities() {
    let (vm, _) = rt();
    vm.run_source(
        r#"
        for _,x in ipairs({0.3,math.pi/2,-math.pi/2}) do
            local y,z=-0.7,0.8
            local a,b,c=CFrame.Angles(x,0,0),CFrame.Angles(0,y,0),CFrame.Angles(0,0,z)
            local function same(f,g)
                assert((f.LookVector-g.LookVector).Magnitude<1e-4)
                assert((f.RightVector-g.RightVector).Magnitude<1e-4)
            end
            local xyz,yxz=a*b*c,b*a*c
            same(xyz,CFrame.Angles(x,y,z))
            same(xyz,CFrame.fromEulerAnglesXYZ(xyz:ToEulerAnglesXYZ()))
            same(yxz,CFrame.fromOrientation(yxz:ToOrientation()))
            same(yxz,CFrame.fromEulerAnglesYXZ(yxz:ToEulerAnglesYXZ()))
        end
    "#,
        "rotations",
        None,
    )
    .unwrap();
}

#[test]
fn descendant_events_reach_the_whole_subtree() {
    let lines = run(r#"
        local added, removing = {}, {}
        workspace.DescendantAdded:Connect(function(d) table.insert(added, d.Name) end)
        workspace.DescendantRemoving:Connect(function(d) table.insert(removing, d.Name) end)
        local model = Instance.new("Model")
        local folder = Instance.new("Folder", model)
        folder.Name = "F"
        local part = Instance.new("Part", folder)
        part.Name = "P"
        task.wait()
        local heard = {}
        part.AncestryChanged:Connect(function(child, parent)
            table.insert(heard, child.Name .. ">" .. (parent and parent.Name or "nil"))
        end)
        model.Parent = workspace
        task.wait()
        model.Parent = nil
        task.wait()
        print(table.concat(added, ","))
        print(table.concat(removing, ","))
        print(table.concat(heard, ","))
    "#);
    assert_eq!(
        lines,
        ["Model,F,P", "Model,F,P", "Model>Workspace,Model>nil"]
    );
}

#[test]
fn destroy_reports_removal_of_the_whole_subtree() {
    let lines = run(r#"
        local model = Instance.new("Model", workspace)
        local part = Instance.new("Part", model)
        part.Name = "P"
        task.wait()
        local removing = 0
        workspace.DescendantRemoving:Connect(function() removing += 1 end)
        part.Destroying:Connect(function() print("destroying") end)
        model:Destroy()
        task.wait()
        print(removing)
    "#);
    assert_eq!(lines, ["destroying", "2"]);
}

#[test]
fn services_cannot_be_destroyed_or_reparented() {
    let lines = run(r#"
        local ws = game:GetService("Workspace")
        local lighting = game:GetService("Lighting")
        Instance.new("Part", ws)
        for _, attempt in {
            function() ws:Destroy() end,
            function() lighting.Parent = nil end,
            function() lighting.Parent = ws end,
        } do
            local ok, err = pcall(attempt)
            print(ok, string.find(tostring(err), "is locked") ~= nil)
        end
        game:ClearAllChildren()
        print(ws.Parent == game, lighting.Parent == game, ws:FindFirstChildOfClass("Part") ~= nil)
    "#);
    assert_eq!(
        lines,
        ["false true", "false true", "false true", "true true true"]
    );
}

#[test]
fn attributes_reject_bad_names_and_unsupported_values() {
    let lines = run(r#"
        local part = Instance.new("Part")
        for _, name in {"", "has space", "a@b", "RBXThing", string.rep("a", 101)} do
            print((pcall(part.SetAttribute, part, name, 1)))
        end
        for _, value in {part, {}, function() end, Ray.new(Vector3.zero, Vector3.one)} do
            print((pcall(part.SetAttribute, part, "Value", value)))
        end
        print(part:GetAttribute("Value"))
        part:SetAttribute("Good_name-1.x/y", Vector3.one)
        part:SetAttribute(string.rep("a", 100), Enum.Material.Wood)
        print(part:GetAttribute("Good_name-1.x/y"), part:GetAttribute(string.rep("a", 100)))
    "#);
    let mut expected = vec!["false"; 9];
    expected.extend(["nil", "1, 1, 1 Enum.Material.Wood"]);
    assert_eq!(lines, expected);
}

#[test]
fn a_model_without_primary_part_pivots_about_its_own_centre() {
    let lines = run(r#"
        local outer = Instance.new("Model", workspace)
        local model = Instance.new("Model", outer)
        local a, b = Instance.new("Part", model), Instance.new("Part", model)
        a.Position, b.Position = Vector3.new(10, 5, 0), Vector3.new(20, 5, 0)
        local function show() print(model:GetPivot().Position, a.Position, b.Position) end
        show()
        model:PivotTo(CFrame.new(0, 50, 0))
        show()
        model:TranslateBy(Vector3.new(0, 0, 3))
        show()
        model:MoveTo(Vector3.new(0, 10, 0))
        show()
        outer:PivotTo(outer:GetPivot() + Vector3.new(100, 0, 0))
        show()
    "#);
    assert_eq!(
        lines,
        [
            "15, 5, 0 10, 5, 0 20, 5, 0",
            "0, 50, 0 -5, 50, 0 5, 50, 0",
            "0, 50, 3 -5, 50, 3 5, 50, 3",
            "0, 10, 0 -5, 10, 0 5, 10, 0",
            "100, 10, 0 95, 10, 0 105, 10, 0",
        ]
    );
}

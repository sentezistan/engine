use super::*;

#[test]
pub(super) fn camera_projection_and_modes() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.viewport(800., 600., 0., 0., 0.).unwrap();
    rt.run_source(
        r#"
local cam=workspace.CurrentCamera
local v,ok=cam:WorldToViewportPoint(cam.Focus.Position)
print(ok,math.abs(v.X-400)<.01,math.abs(v.Y-300)<.01)
local r=cam:ScreenPointToRay(400,300)
assert(typeof(r)=="Ray" and r.Unit.Direction.Magnitude>0.999)
print(r.Direction:Dot(cam.CFrame.LookVector)>.999)
cam.CameraType=Enum.CameraType.Scriptable
cam.CFrame=CFrame.new(12,3,4)
"#,
        "test",
        None,
    )
    .unwrap();
    rt.step(0.016);
    rt.run_source(
        "print(workspace.CurrentCamera.CFrame.Position)",
        "test",
        None,
    )
    .unwrap();
    assert_eq!(
        log.lines()
            .into_iter()
            .take(5)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        ["true true true", "true", "12, 3, 4"]
    );
}

#[test]
pub(super) fn input_priority_mouse_and_focus() {
    let (rt, log) = rt();
    rt.run_scripts();
    rt.run_source(r#"
local cas=game:GetService('ContextActionService')
local u=game:GetService('UserInputService')
cas:BindAction('low',function() print('low') end,false,Enum.KeyCode.W)
cas:BindActionAtPriority('high',function(n,s) print(n,s.Name) return Enum.ContextActionResult.Sink end,false,3000,Enum.KeyCode.W)
u.InputBegan:Connect(function(i,g) print(i.KeyCode.Name,g,#u:GetKeysPressed()) end)
game.Players.LocalPlayer:GetMouse().Button1Down:Connect(function() print('click') end)
"#,"test",None).unwrap();
    rt.input("Keyboard", "W", "Begin", 20., 20., 0.).unwrap();
    rt.input("Blur", "", "End", 0., 0., 0.).unwrap();
    rt.input("MouseButton1", "Unknown", "Begin", 20., 20., 0.)
        .unwrap();
    assert_eq!(
        log.lines()
            .into_iter()
            .take(7)
            .map(|l| l.text)
            .collect::<Vec<_>>(),
        [
            "high Begin",
            "W true 1",
            "high End",
            "click",
            "None false 0"
        ]
    );
}

#[test]
pub(super) fn camera_projection_is_engine_api_in_every_run_mode() {
    for mode in [RunMode::Edit, RunMode::Server] {
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        let log = OutputLog::default();
        let rt = LuauRuntime::new(dm, log.clone(), mode).unwrap();
        rt.viewport(800., 600., 0., 0., 0.).unwrap();
        rt.run_source(
            r#"
local cam=workspace.CurrentCamera
cam.CFrame=CFrame.new(0,0,10)
local v,ok=cam:WorldToViewportPoint(Vector3.zero)
print(ok,v.X,v.Y,v.Z)
local r=cam:ViewportPointToRay(400,300,2)
print(r.Origin,r.Direction)
"#,
            "test",
            None,
        )
        .unwrap();
        let out: Vec<String> = log.lines().into_iter().map(|l| l.text).collect();
        assert_eq!(out, ["true 400 300 10", "0, 0, 8 0, 0, -1"], "{mode:?}");
    }
}

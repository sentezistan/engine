use sentez_project::{place, templates};
use sentez_runtime::Game;
fn game() -> Game {
    let mut dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let players = dm.find_service("StarterPlayer").unwrap();
    let preset = sentez_types::Variant::String("tps_shoulder".into());
    dm.set_attribute(players, "CameraPreset", Some(preset));
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    tick(&g, 60);
    g
}
fn tick(g: &Game, n: usize) {
    for _ in 0..n {
        g.tick(1. / 60.);
    }
}
fn run(g: &Game, src: &str) {
    g.runtime.run_source(&format!("local c=workspace.CurrentCamera; local r=game.Players.LocalPlayer.Character.PrimaryPart; local eye=c.CFrame.Position; {src}"),"camera probe",None).unwrap();
}
fn input(g: &Game, kind: &str, key: &str, state: &str) {
    g.runtime.input(kind, key, state, 0., 0., 0.).unwrap();
}
#[test]
fn spring_arm_filters_character_retracts_and_recovers() {
    let g = game();
    run(&g,"assert(eye.Z-r.Position.Z>7); _G.normal=eye.Z; _G.wall=Instance.new('Part',r.Parent); _G.wall.Anchored=true; _G.wall.Size=Vector3.new(30,30,1); _G.wall.Position=r.Position+Vector3.new(0,0,3)");
    tick(&g, 12);
    run(
        &g,
        "assert(math.abs(eye.Z-_G.normal)<0.1); _G.wall.Parent=workspace",
    );
    tick(&g, 20);
    run(&g,"assert(eye.Z-r.Position.Z<2.5 and r.LocalTransparencyModifier>0); _G.short=eye.Z; _G.wall:Destroy()");
    tick(&g, 2);
    run(&g, "assert(eye.Z>_G.short and eye.Z<_G.normal-1)");
    tick(&g, 80);
    run(
        &g,
        "assert(math.abs(eye.Z-_G.normal)<0.1 and r.LocalTransparencyModifier<0.01)",
    );
}
#[test]
fn shoulder_ads_pitch_and_blur() {
    let g = game();
    assert_eq!(
        g.runtime.cursor().unwrap(),
        (false, "LockCenter".to_owned())
    );
    run(&g, "assert(eye.X>r.Position.X+1); _G.normal=eye");
    input(&g, "Keyboard", "Q", "Begin");
    tick(&g, 1);
    run(&g, "assert(eye.X<_G.normal.X and eye.X>r.Position.X)");
    tick(&g, 45);
    run(&g, "assert(eye.X<r.Position.X-1)");
    input(&g, "MouseButton2", "Unknown", "Begin");
    tick(&g, 25);
    run(&g,"assert(math.abs(c.FieldOfView-48)<0.1 and eye.Z<_G.normal.Z-2 and math.abs(eye.X-r.Position.X)<1.3)");
    input(&g, "Blur", "", "End");
    tick(&g, 25);
    run(&g, "assert(math.abs(c.FieldOfView-70)<0.1)");
    g.runtime.viewport(800., 600., 0., 10000., 0.).unwrap();
    tick(&g, 30);
    run(
        &g,
        "assert(math.abs(math.asin(-c.CFrame.LookVector.Y)-1.45)<0.01)",
    );
}
#[test]
fn sprint_and_crouch_camera() {
    let g = game();
    run(&g, "_G.y=eye.Y");
    input(&g, "Keyboard", "C", "Begin");
    tick(&g, 60);
    run(&g, "assert(eye.Y<_G.y-0.65)");
    input(&g, "Keyboard", "C", "End");
    input(&g, "Keyboard", "W", "Begin");
    input(&g, "Keyboard", "X", "Begin");
    tick(&g, 45);
    run(&g, "assert(c.FieldOfView>79 and eye.Y>_G.y-0.1)");
}

#[test]
fn locked_first_person_returns_to_limited_classic_zoom() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    tick(&g, 5);
    run(
        &g,
        "r.LocalTransparencyModifier=0.25;game.Players.LocalPlayer.CameraMode=Enum.CameraMode.LockFirstPerson",
    );
    tick(&g, 3);
    run(
        &g,
        r#"
        local p=game.Players.LocalPlayer
        assert(game:GetService("UserInputService").MouseBehavior==Enum.MouseBehavior.LockCenter)
        assert((workspace.CurrentCamera.CFrame.Position-p.Character.PrimaryPart.Position).Magnitude<2)
        assert(r.LocalTransparencyModifier==1)
        p.CameraMode=Enum.CameraMode.Classic
        p.CameraMaxZoomDistance=6
        p.CameraMinZoomDistance=6
    "#,
    );
    tick(&g, 3);
    run(
        &g,
        r#"
        assert(r.LocalTransparencyModifier==0.25)
        local cam=workspace.CurrentCamera
        assert(math.abs((cam.CFrame.Position-cam.Focus.Position).Magnitude-6)<0.01)
        assert(game:GetService("UserInputService").MouseBehavior==Enum.MouseBehavior.Default)
    "#,
    );
}

#[test]
fn first_person_turns_the_body_and_keeps_scripted_transparency() {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    let g = Game::from_json(&place::to_json(&dm).unwrap()).unwrap();
    g.start();
    tick(&g, 30);
    run(&g, "local tool=Instance.new('Tool'); local h=Instance.new('Part'); h.Name='Handle'; h.Parent=tool; tool.Parent=r.Parent; game.Players.LocalPlayer.CameraMode=Enum.CameraMode.LockFirstPerson");
    tick(&g, 3);
    g.runtime.viewport(800., 600., 200., 0., 0.).unwrap();
    tick(&g, 5);
    run(&g, "local look=c.CFrame.LookVector; local flat=Vector3.new(look.X,0,look.Z).Unit; assert(r.CFrame.LookVector:Dot(flat)>0.99, 'body does not follow'); assert(r.Parent.Tool.Handle.LocalTransparencyModifier==0, 'held tool hidden'); r.LocalTransparencyModifier=0.5");
    tick(&g, 3);
    run(&g, "game.Players.LocalPlayer.CameraMode=Enum.CameraMode.Classic; game.Players.LocalPlayer.CameraMinZoomDistance=8");
    tick(&g, 3);
    run(&g, "assert(r.LocalTransparencyModifier==0.5, 'script value lost'); assert(r.Parent.Humanoid.AutoRotate, 'rotation not restored')");
}

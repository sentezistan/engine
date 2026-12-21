use super::Viewport;
use crate::session::EditorSession;
use egui::{Event, Key, Modifiers, RawInput};
use sentez_player::Player;
use sentez_project::{place, templates};
use sentez_runtime::Game;

const FRAMES: usize = 150;
const PRESS_W: usize = 10;
const PRESS_SPACE: usize = 40;
const RELEASE_SPACE: usize = 55;
const BLUR: usize = 100;
const SCREEN: [f32; 2] = [800., 600.];

const PROBE: &str = r#"
local player = game.Players.LocalPlayer
local root = player and player.Character and player.Character.PrimaryPart
local p = root and root.Position or Vector3.zero
local c = workspace.CurrentCamera.CFrame.Position
local input = game:GetService('UserInputService')
print(string.format('%.3f %.3f %.3f|%.3f %.3f %.3f|W=%s|Space=%s', p.X, p.Y, p.Z, c.X, c.Y, c.Z,
    tostring(input:IsKeyDown(Enum.KeyCode.W)), tostring(input:IsKeyDown(Enum.KeyCode.Space))))
"#;

fn key(key: Key, pressed: bool) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

fn recording() -> Vec<RawInput> {
    (0..FRAMES)
        .map(|frame| {
            let mut events = vec![Event::PointerMoved(egui::pos2(400., 300.))];
            match frame {
                PRESS_W => events.push(key(Key::W, true)),
                PRESS_SPACE => events.push(key(Key::Space, true)),
                RELEASE_SPACE => events.push(key(Key::Space, false)),
                BLUR => events.push(Event::WindowFocused(false)),
                _ => {}
            }
            RawInput {
                time: Some(frame as f64 / 60.),
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN.into())),
                focused: frame < BLUR,
                events,
                ..Default::default()
            }
        })
        .collect()
}

fn place_json() -> String {
    let dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    place::to_json(&dm).unwrap()
}

fn last_line(log: &sentez_luau::OutputLog) -> String {
    log.lines().pop().map(|l| l.text).unwrap_or_default()
}

fn player_trace(json: &str) -> (Vec<String>, sentez_render::camera::Camera) {
    let game = Game::from_json(json).unwrap();
    game.start();
    let mut player = Player::new(game);
    let ctx = egui::Context::default();
    let mut trace = Vec::new();
    for raw in recording() {
        let _ = ctx.run(raw, |ctx| player.frame(ctx));
        player
            .game()
            .runtime
            .run_source(PROBE, "probe", None)
            .unwrap();
        trace.push(last_line(&player.game().log));
    }
    (trace, player.camera().clone())
}

fn studio_trace(json: &str) -> (Vec<String>, sentez_render::camera::Camera) {
    let dm = place::from_json(sentez_reflection::embedded(), json)
        .unwrap()
        .0;
    let mut session = EditorSession::with_model(dm, None);
    session.play();
    let mut viewport = Viewport::default();
    let ctx = egui::Context::default();
    let mut trace = Vec::new();
    for raw in recording() {
        let _ = ctx.run(raw, |ctx| {
            let dt = ctx.input(|i| i.stable_dt) as f64;
            session.tick(dt);
            egui::CentralPanel::default().show(ctx, |ui| viewport.show(ui, &mut session));
        });
        session
            .play
            .as_ref()
            .unwrap()
            .runtime
            .run_source(PROBE, "probe", None)
            .unwrap();
        trace.push(last_line(&session.log));
    }
    (trace, viewport.game_view.clone())
}

#[test]
fn the_player_and_studio_play_the_same_recorded_input_identically() {
    let json = place_json();
    let (player, player_view) = player_trace(&json);
    let (studio, studio_view) = studio_trace(&json);
    assert_eq!(player.len(), studio.len());
    for (frame, (a, b)) in player.iter().zip(&studio).enumerate() {
        assert_eq!(a, b, "frame {frame}");
    }
    assert_eq!(player_view.eye, studio_view.eye);
    assert_eq!(player_view.yaw, studio_view.yaw);
    assert_eq!(player_view.pitch, studio_view.pitch);

    let at = |frame: usize| player[frame].clone();
    let position = |line: &str| line.split('|').next().unwrap().to_owned();
    let camera = |line: &str| line.split('|').nth(1).unwrap().to_owned();
    assert_ne!(
        position(&at(PRESS_W - 1)),
        position(&at(PRESS_SPACE - 1)),
        "W walks"
    );
    assert_ne!(
        camera(&at(PRESS_W - 1)),
        camera(&at(PRESS_SPACE - 1)),
        "the camera follows"
    );
    assert!(
        at(PRESS_SPACE - 1).contains("W=true"),
        "{}",
        at(PRESS_SPACE - 1)
    );
    assert!(
        at(BLUR - 1).contains("W=true|Space=false"),
        "{}",
        at(BLUR - 1)
    );
    assert!(
        at(BLUR + 1).contains("W=false|Space=false"),
        "{}",
        at(BLUR + 1)
    );
}

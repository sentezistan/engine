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
const POINTER: egui::Pos2 = egui::pos2(300., 200.);
const LOOK_FROM: usize = 10;
const LOOK_TO: usize = 50;
const LOOK_STEP: f32 = 6.;
const LOCK_AT: usize = 5;
const UNLOCK_AT: usize = 60;
const RELOCK_AT: usize = 80;
const DRAG_FROM: usize = 10;
const DRAG_TO: usize = 50;
const BLUR_IN_DRAG: usize = 30;
const NEVER: usize = FRAMES;

const PROBE: &str = r#"
local player = game.Players.LocalPlayer
local root = player and player.Character and player.Character.PrimaryPart
local p = root and root.Position or Vector3.zero
local c = workspace.CurrentCamera.CFrame.Position
local input = game:GetService('UserInputService')
print(string.format('%.3f %.3f %.3f|%.3f %.3f %.3f|W=%s|Space=%s|Mouse=%s', p.X, p.Y, p.Z, c.X, c.Y, c.Z,
    tostring(input:IsKeyDown(Enum.KeyCode.W)), tostring(input:IsKeyDown(Enum.KeyCode.Space)), input.MouseBehavior.Name))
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

type Events = fn(usize) -> Vec<Event>;

struct Scenario<'a> {
    events: Events,
    blur: usize,
    scripts: &'a [(usize, &'a str)],
}

struct Frame {
    line: String,
    cursor: Vec<String>,
}

fn recording(events: Events, blur: usize) -> Vec<RawInput> {
    (0..FRAMES)
        .map(|frame| {
            let mut all = vec![Event::PointerMoved(POINTER)];
            all.extend(events(frame));
            if frame == blur {
                all.push(Event::WindowFocused(false));
            }
            RawInput {
                time: Some(frame as f64 / 60.),
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN.into())),
                focused: frame < blur,
                events: all,
                ..Default::default()
            }
        })
        .collect()
}

fn keys(frame: usize) -> Vec<Event> {
    match frame {
        PRESS_W => vec![key(Key::W, true)],
        PRESS_SPACE => vec![key(Key::Space, true)],
        RELEASE_SPACE => vec![key(Key::Space, false)],
        _ => vec![],
    }
}

fn mouse_look(frame: usize) -> Vec<Event> {
    if (LOOK_FROM..LOOK_TO).contains(&frame) {
        vec![Event::MouseMoved(egui::vec2(LOOK_STEP, 0.))]
    } else {
        vec![]
    }
}

fn right_drag(frame: usize) -> Vec<Event> {
    let button = |pressed| Event::PointerButton {
        pos: POINTER,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    match frame {
        DRAG_FROM => vec![button(true)],
        DRAG_TO => vec![button(false)],
        _ => mouse_look(frame),
    }
}

fn cursor_commands(output: &egui::FullOutput) -> Vec<String> {
    output
        .viewport_output
        .values()
        .flat_map(|v| v.commands.iter())
        .filter(|c| {
            matches!(
                c,
                egui::ViewportCommand::CursorGrab(_)
                    | egui::ViewportCommand::CursorVisible(_)
                    | egui::ViewportCommand::CursorPosition(_)
            )
        })
        .map(|c| format!("{c:?}"))
        .collect()
}

fn place_json() -> String {
    let mut dm =
        templates::instantiate(sentez_reflection::embedded(), &templates::builtin()[0]).unwrap();
    // These scenarios exercise the cursor lock, which the over-the-shoulder preset takes.
    let players = dm.find_service("StarterPlayer").unwrap();
    let preset = sentez_types::Variant::String("tps_shoulder".into());
    dm.set_attribute(players, "CameraPreset", Some(preset));
    place::to_json(&dm).unwrap()
}

fn last_line(log: &sentez_luau::OutputLog) -> String {
    log.lines().pop().map(|l| l.text).unwrap_or_default()
}

fn player_trace(
    json: &str,
    scenario: &Scenario<'_>,
) -> (Vec<Frame>, sentez_render::camera::Camera) {
    let game = Game::from_json(json).unwrap();
    game.start();
    let mut player = Player::new(game);
    let ctx = egui::Context::default();
    let mut trace = Vec::new();
    for (frame, raw) in recording(scenario.events, scenario.blur)
        .into_iter()
        .enumerate()
    {
        let output = ctx.run(raw, |ctx| player.frame(ctx));
        let runtime = &player.game().runtime;
        for (_, source) in scenario.scripts.iter().filter(|(at, _)| *at == frame) {
            runtime.run_source(source, "scenario", None).unwrap();
        }
        runtime.run_source(PROBE, "probe", None).unwrap();
        trace.push(Frame {
            line: last_line(&player.game().log),
            cursor: cursor_commands(&output),
        });
    }
    (trace, player.camera().clone())
}

fn studio_trace(
    json: &str,
    scenario: &Scenario<'_>,
) -> (Vec<Frame>, sentez_render::camera::Camera) {
    let dm = place::from_json(sentez_reflection::embedded(), json)
        .unwrap()
        .0;
    let mut session = EditorSession::with_model(dm, None);
    session.play();
    let mut viewport = Viewport::default();
    let ctx = egui::Context::default();
    let mut trace = Vec::new();
    for (frame, raw) in recording(scenario.events, scenario.blur)
        .into_iter()
        .enumerate()
    {
        let output = ctx.run(raw, |ctx| {
            let dt = ctx.input(|i| i.stable_dt) as f64;
            session.tick(dt);
            egui::CentralPanel::default().show(ctx, |ui| viewport.show(ui, &mut session));
        });
        let runtime = &session.play.as_ref().unwrap().runtime;
        for (_, source) in scenario.scripts.iter().filter(|(at, _)| *at == frame) {
            runtime.run_source(source, "scenario", None).unwrap();
        }
        runtime.run_source(PROBE, "probe", None).unwrap();
        trace.push(Frame {
            line: last_line(&session.log),
            cursor: cursor_commands(&output),
        });
    }
    (trace, viewport.game_view.clone())
}

fn both(scenario: &Scenario<'_>) -> Vec<Frame> {
    let json = place_json();
    let (player, player_view) = player_trace(&json, scenario);
    let (studio, studio_view) = studio_trace(&json, scenario);
    assert_eq!(player.len(), studio.len());
    for (frame, (a, b)) in player.iter().zip(&studio).enumerate() {
        assert_eq!(a.line, b.line, "frame {frame}");
        assert_eq!(a.cursor, b.cursor, "cursor commands, frame {frame}");
    }
    assert_eq!(player_view.eye, studio_view.eye);
    assert_eq!(player_view.yaw, studio_view.yaw);
    assert_eq!(player_view.pitch, studio_view.pitch);
    player
}

fn camera(frame: &Frame) -> &str {
    frame.line.split('|').nth(1).unwrap()
}

fn has(frame: &Frame, command: &str) -> bool {
    frame.cursor.iter().any(|c| c == command)
}

fn locked() -> String {
    format!(
        "{:?}",
        egui::ViewportCommand::CursorGrab(egui::CursorGrab::Locked)
    )
}

fn released() -> String {
    format!(
        "{:?}",
        egui::ViewportCommand::CursorGrab(egui::CursorGrab::None)
    )
}

fn shown() -> String {
    format!("{:?}", egui::ViewportCommand::CursorVisible(true))
}

fn set_behavior(name: &str) -> String {
    format!("game:GetService('UserInputService').MouseBehavior = Enum.MouseBehavior.{name}")
}

#[test]
fn the_player_and_studio_play_the_same_recorded_input_identically() {
    let player = both(&Scenario {
        events: keys,
        blur: BLUR,
        scripts: &[],
    });

    let at = |frame: usize| player[frame].line.clone();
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

#[test]
fn the_cursor_lock_of_the_game_holds_in_both_clients_and_follows_the_script() {
    let unlock = set_behavior("Default");
    let relock = set_behavior("LockCenter");
    let trace = both(&Scenario {
        events: mouse_look,
        blur: NEVER,
        scripts: &[(UNLOCK_AT, &unlock), (RELOCK_AT, &relock)],
    });
    assert!(
        has(&trace[0], &locked()),
        "the default camera locks at once: {:?}",
        trace[0].cursor
    );
    assert!(
        trace[1..=UNLOCK_AT].iter().all(|f| !has(f, &released())),
        "the lock holds"
    );
    assert_ne!(
        camera(&trace[LOOK_FROM - 1]),
        camera(&trace[LOOK_TO - 1]),
        "motion turns the camera"
    );
    assert!(has(&trace[UNLOCK_AT + 1], &released()));
    assert!(has(&trace[UNLOCK_AT + 1], &shown()));
    assert!(trace[UNLOCK_AT + 2..=RELOCK_AT]
        .iter()
        .all(|f| f.cursor.is_empty()));
    assert!(
        has(&trace[RELOCK_AT + 1], &locked()),
        "{:?}",
        trace[RELOCK_AT + 1].cursor
    );
}

#[test]
fn locking_at_the_current_position_does_not_recentre_the_cursor() {
    let current = set_behavior("LockCurrentPosition");
    let trace = both(&Scenario {
        events: mouse_look,
        blur: NEVER,
        scripts: &[(LOCK_AT, &current)],
    });
    let regrab = &trace[LOCK_AT + 1].cursor;
    assert_eq!(regrab.last(), Some(&locked()), "{regrab:?}");
    let hidden = regrab
        .iter()
        .rposition(|c| c.starts_with("CursorVisible(false"))
        .unwrap();
    assert!(
        regrab[hidden..]
            .iter()
            .all(|c| !c.starts_with("CursorPosition")),
        "{regrab:?}"
    );
    assert_ne!(camera(&trace[LOOK_FROM - 1]), camera(&trace[LOOK_TO - 1]));
}

#[test]
fn a_right_button_drag_grabs_turns_and_releases_in_both_clients() {
    let unlock = set_behavior("Default");
    let trace = both(&Scenario {
        events: right_drag,
        blur: NEVER,
        scripts: &[(1, &unlock)],
    });
    assert!(trace[3..DRAG_FROM].iter().all(|f| f.cursor.is_empty()));
    assert!(
        has(&trace[DRAG_FROM], &locked()),
        "{:?}",
        trace[DRAG_FROM].cursor
    );
    assert_ne!(camera(&trace[DRAG_FROM - 1]), camera(&trace[DRAG_TO - 1]));
    assert!(
        has(&trace[DRAG_TO], &released()),
        "{:?}",
        trace[DRAG_TO].cursor
    );
    assert!(has(&trace[DRAG_TO], &shown()));
}

#[test]
fn losing_focus_releases_a_lock_and_a_drag_in_both_clients() {
    let locked_trace = both(&Scenario {
        events: mouse_look,
        blur: BLUR,
        scripts: &[],
    });
    assert!(has(&locked_trace[0], &locked()));
    assert!(!has(&locked_trace[BLUR - 1], &released()));
    assert!(
        has(&locked_trace[BLUR], &released()),
        "{:?}",
        locked_trace[BLUR].cursor
    );
    assert!(has(&locked_trace[BLUR], &shown()));

    let unlock = set_behavior("Default");
    let dragged = both(&Scenario {
        events: right_drag,
        blur: BLUR_IN_DRAG,
        scripts: &[(1, &unlock)],
    });
    assert!(has(&dragged[DRAG_FROM], &locked()));
    assert!(!has(&dragged[BLUR_IN_DRAG - 1], &released()));
    assert!(
        has(&dragged[BLUR_IN_DRAG], &released()),
        "{:?}",
        dragged[BLUR_IN_DRAG].cursor
    );
}

#[test]
fn counter_is_painted_and_clicked_in_both_clients_and_resets_on_stop() {
    const JSON: &str = include_str!("../../../../examples/button-counter/game.snplace");
    fn raw(press: Option<bool>) -> RawInput {
        let pos = egui::pos2(40., 30.);
        let mut events = vec![Event::PointerMoved(pos)];
        if let Some(pressed) = press {
            events.push(Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            });
        }
        RawInput {
            events,
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN.into())),
            ..Default::default()
        }
    }
    fn painted(output: egui::FullOutput, expected: &str) {
        assert!(output.shapes.iter().any(|s|matches!(&s.shape,egui::Shape::Text(t) if t.galley.text()==expected && t.pos.x<180. && t.pos.y<60.)),"missing counter {expected}");
    }
    let game = Game::from_json(JSON).unwrap();
    game.start();
    let mut player = Player::new(game);
    let ctx = egui::Context::default();
    for (press, value) in [(None, "0"), (Some(true), "0"), (Some(false), "1")] {
        painted(ctx.run(raw(press), |ctx| player.frame(ctx)), value);
    }
    let dm = place::from_json(sentez_reflection::embedded(), JSON)
        .unwrap()
        .0;
    let mut session = EditorSession::with_model(dm, None);
    let mut viewport = Viewport::default();
    let ctx = egui::Context::default();
    let mut draw = |s: &mut EditorSession, press| {
        ctx.run(raw(press), |ctx| {
            s.tick(1. / 60.);
            egui::CentralPanel::default().show(ctx, |ui| viewport.show(ui, s));
        })
    };
    painted(draw(&mut session, None), "0");
    session.play();
    painted(draw(&mut session, Some(true)), "0");
    session.stop();
    painted(draw(&mut session, None), "0");
    session.play();
    painted(draw(&mut session, Some(false)), "0");
    painted(draw(&mut session, Some(true)), "0");
    painted(draw(&mut session, Some(false)), "1");
}

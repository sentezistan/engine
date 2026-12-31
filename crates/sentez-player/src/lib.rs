//! Plays the game embedded in this executable (or a `.snplace` given as the first argument).

pub mod diagnostics;
mod viewport;
use sentez_render::Camera;
use sentez_runtime::play::{camera::game_camera, cursor::Cursor, input, text_box::TextBoxInput};
use sentez_runtime::Game;

pub struct Player {
    game: Game,
    viewport: Option<viewport::Viewport>,
    camera: Camera,
    cursor: Cursor,
    text_box: TextBoxInput,
    console: bool,
    ended: Option<String>,
    /// Local assets beside the loaded place or executable.
    assets: Option<std::path::PathBuf>,
}

impl Player {
    pub fn new(game: Game) -> Self {
        Self {
            game,
            viewport: None,
            camera: Camera::default(),
            cursor: Cursor::default(),
            text_box: TextBoxInput::default(),
            console: false,
            ended: None,
            assets: None,
        }
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    /// Why the game stopped, once a VM was cut by its execution budget.
    pub fn ended(&self) -> Option<&str> {
        self.ended.as_deref()
    }

    /// One window frame: step the game, forward egui input, follow the game's camera, paint.
    pub fn frame(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.stable_dt);
        if self.ended.is_none() {
            self.game.tick(dt as f64);
            self.end_if_cut(ctx);
        }
        ctx.request_repaint();

        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let (resp, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                sentez_render::gui::set_assets(painter.ctx(), self.assets.as_deref());
                let mut screen = None;
                if self.ended.is_some() {
                    self.cursor.release(ctx);
                } else {
                    let mode = self.game.runtime.cursor().ok().map(|(_, mode)| mode);
                    let look = self
                        .cursor
                        .pointer(ui, &resp, mode.as_deref(), true)
                        .map_or(egui::Vec2::ZERO, |drag| drag.delta);
                    screen = Some(input::update(ui, &resp, &self.game.runtime, look));
                    self.end_if_cut(ctx);
                }
                if let Some(camera) = game_camera(&self.game.dm.borrow()) {
                    self.camera = camera;
                }
                if ctx.input(|i| i.key_pressed(egui::Key::F9)) {
                    self.console = !self.console;
                }
                let mut scene =
                    sentez_render::extract_with(&self.game.dm.borrow(), self.assets.as_deref());
                scene.sky_settings.assets.clone_from(&self.assets);
                if let Some(viewport) = &mut self.viewport {
                    viewport.paint(&painter, resp.rect, &scene, &self.camera);
                } else {
                    sentez_render::egui_paint::paint(&painter, resp.rect, &scene, &self.camera);
                }
                if let Some(screen) = screen.filter(|_| self.ended.is_none()) {
                    self.text_box
                        .show(ui, &resp, &self.game.runtime, &screen.elements, &painter);
                    screen.paint_interactions(&painter);
                    self.end_if_cut(ui.ctx());
                } else {
                    self.text_box.clear();
                    sentez_render::gui::paint(&painter, resp.rect, &self.game.dm.borrow(), true);
                }
                if self.console {
                    let text = self.game.log.with_lines(|lines| {
                        lines
                            .iter()
                            .rev()
                            .take(14)
                            .rev()
                            .map(|l| l.text.as_str())
                            .collect::<Vec<_>>()
                            .join("\n")
                    });
                    painter.text(
                        resp.rect.left_top() + egui::vec2(8.0, 8.0),
                        egui::Align2::LEFT_TOP,
                        text,
                        egui::FontId::monospace(12.0),
                        egui::Color32::WHITE,
                    );
                }
            });
    }

    /// A VM that hit its execution budget is not trusted again: the game ends.
    fn end_if_cut(&mut self, ctx: &egui::Context) {
        if self.ended.is_some() {
            return;
        }
        let Some(abort) = self.game.runtime.take_abort() else {
            return;
        };
        diagnostics::record(&format!("sentez-player: {}", abort.message));
        self.game.runtime.shutdown();
        self.cursor.release(ctx);
        self.ended = Some(abort.message);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }
}

impl eframe::App for Player {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        self.frame(ctx);
    }
}

/// Runs the game embedded in this executable (or a `.snplace` given as the first argument).
pub fn run() -> eframe::Result<()> {
    let title = sentez_types::text::get("player_player.sentez_engine_game");
    let loaded = sentez_runtime::locate_game()
        .and_then(|(json, source)| Ok((Game::from_source(&json, Some(&source))?, source)));
    let (game, source) = match loaded {
        Ok(loaded) => loaded,
        Err(e) => {
            diagnostics::fatal(title, &format!("sentez-player: {e}"));
            std::process::exit(2);
        }
    };
    game.start();
    let mut window = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 720.0])
        .with_title(sentez_types::text::get("player_player.sentez_engine_game"));
    if let Some(icon) = sentez_project::brand::window_icon() {
        window = window.with_icon(egui::IconData {
            rgba: icon.rgba,
            width: icon.width,
            height: icon.height,
        });
    }
    let options = eframe::NativeOptions {
        viewport: window,
        ..Default::default()
    };
    let started = eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            let mut player = Player::new(game);
            let assets = sentez_project::pack::assets_beside(&source);
            for id in sentez_project::pack::missing_assets(&player.game.dm.borrow(), &assets) {
                diagnostics::record(&sentez_types::text::fill("player.missing_asset", &[&id]));
            }
            player.assets = Some(assets);
            player.viewport = cc.wgpu_render_state.clone().map(viewport::Viewport::new);
            Ok(Box::new(player))
        }),
    );
    if let Err(e) = &started {
        diagnostics::fatal(title, &format!("sentez-player: {e}"));
    }
    started
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_dom::DataModel;
    use sentez_luau::{Budget, LuauRuntime, OutputLog, RunMode};
    use std::cell::RefCell;
    use std::rc::Rc;

    fn cut_game() -> Game {
        game_with(Budget {
            time_limit_ms: 50,
            ..Budget::configured().unwrap()
        })
    }

    pub(super) fn game_with(budget: Budget) -> Game {
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        let log = OutputLog::default();
        let runtime =
            LuauRuntime::with_budget(dm.clone(), log.clone(), RunMode::Play, budget).unwrap();
        Game {
            dm,
            runtime,
            log,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn typing_in_a_textbox_edits_it_and_reports_focus() {
        let game = Game::from_json(include_str!(
            "../../../examples/button-counter/game.snplace"
        ))
        .unwrap();
        game.start();
        game.tick(0.016);
        game.runtime
            .run_source(
                r#"
            local gui = Instance.new("ScreenGui")
            gui.IgnoreGuiInset = true
            gui.DisplayOrder = 10
            gui.Parent = game.Players.LocalPlayer.PlayerGui
            local box = Instance.new("TextBox")
            box.Name = "Chat"
            box.Position = UDim2.fromOffset(200, 150)
            box.Size = UDim2.fromOffset(150, 40)
            box.Parent = gui
            box.Focused:Connect(function() print("focused") end)
            box.FocusLost:Connect(function(enter) print("lost", enter, box.Text) end)
        "#,
                "setup",
                None,
            )
            .unwrap();
        let mut player = Player::new(game);
        let ctx = egui::Context::default();
        let at = egui::pos2(260., 170.);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let enter = egui::Event::Key {
            key: egui::Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        };
        for events in [
            vec![],
            vec![egui::Event::PointerMoved(at), button(true)],
            vec![button(false)],
            vec![],
            vec![egui::Event::Text("hello".into())],
            vec![enter],
            vec![],
        ] {
            let _ = ctx.run(
                egui::RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(400., 300.),
                    )),
                    ..Default::default()
                },
                |ctx| player.frame(ctx),
            );
        }
        let lines: Vec<_> = player
            .game()
            .log
            .lines()
            .into_iter()
            .map(|l| l.text)
            .collect();
        assert_eq!(lines, ["focused", "lost true hello"]);
    }

    fn closes(output: &egui::FullOutput) -> bool {
        output.viewport_output.values().any(|v| {
            v.commands
                .iter()
                .any(|c| matches!(c, egui::ViewportCommand::Close))
        })
    }

    #[test]
    fn a_cut_vm_ends_the_game_and_closes_the_window() {
        let game = cut_game();
        game.runtime
            .run_source("while true do end", "Loop", None)
            .ok();
        let mut player = Player::new(game);
        let ctx = egui::Context::default();
        let first = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert!(player.ended().is_some_and(|m| !m.is_empty()));
        assert!(closes(&first));
        let leftover = player.game().runtime.take_abort();
        assert!(leftover.is_none(), "the abort is consumed once");
        let second = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert!(!closes(&second), "a finished game does not close twice");
    }

    const BEATS: &str = "print(workspace:GetAttribute('beats'))";

    fn beats(player: &Player) -> String {
        player
            .game()
            .runtime
            .run_source(BEATS, "beats", None)
            .unwrap();
        player.game().log.lines().pop().unwrap().text
    }

    fn pressed(key: egui::Key) -> egui::RawInput {
        egui::RawInput {
            focused: true,
            events: vec![egui::Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn a_cut_during_input_ends_the_game_before_the_vm_runs_again() {
        let game = cut_game();
        game.start();
        game.runtime
            .run_source(
                "workspace:SetAttribute('beats', 0)\n\
                 game:GetService('RunService').Heartbeat:Connect(function()\n\
                   workspace:SetAttribute('beats', workspace:GetAttribute('beats') + 1)\n\
                 end)\n\
                 game:GetService('UserInputService').InputBegan:Connect(function()\n\
                   while true do end\n\
                 end)",
                "Setup",
                None,
            )
            .unwrap();
        let mut player = Player::new(game);
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert!(player.ended().is_none());
        let before = beats(&player);
        let cut = ctx.run(pressed(egui::Key::A), |ctx| player.frame(ctx));
        assert!(
            player.ended().is_some(),
            "the cut is noticed in the frame it happens"
        );
        assert!(closes(&cut));
        let after = beats(&player);
        let _ = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert_eq!(beats(&player), after, "a cut VM is not stepped again");
        assert_ne!(before, "nil");
    }

    #[test]
    fn a_memory_error_swallowed_by_pcall_still_ends_the_game() {
        let game = game_with(Budget {
            memory_limit_mib: 24,
            ..Budget::configured().unwrap()
        });
        game.runtime
            .run_source(
                "pcall(function() local t = {} while true do t[#t + 1] = {1, 2, 3, 4} end end)",
                "Swallow",
                None,
            )
            .unwrap();
        let mut player = Player::new(game);
        let ctx = egui::Context::default();
        let out = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert!(player.ended().is_some_and(|m| m.contains("memory")));
        assert!(closes(&out));
    }

    #[test]
    fn a_healthy_game_keeps_running() {
        let dm = Rc::new(RefCell::new(DataModel::new(sentez_reflection::embedded())));
        let log = OutputLog::default();
        let runtime = LuauRuntime::new(dm.clone(), log.clone(), RunMode::Play).unwrap();
        let mut player = Player::new(Game {
            dm,
            runtime,
            log,
            warnings: Vec::new(),
        });
        let ctx = egui::Context::default();
        let out = ctx.run(egui::RawInput::default(), |ctx| player.frame(ctx));
        assert!(player.ended().is_none());
        assert!(!closes(&out));
    }
}

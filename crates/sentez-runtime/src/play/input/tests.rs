use super::*;
use crate::play::text_box::TextBoxInput;
use crate::Game;
use egui::{pos2, Context, RawInput};
fn game() -> Game {
    let game = Game::from_json(include_str!(
        "../../../../../examples/button-counter/game.snplace"
    ))
    .unwrap();
    game.start();
    game.tick(0.016);
    game.runtime.run_source(r#"
        local b=game.Players.LocalPlayer.PlayerGui.ScreenGui.Counter
        b.MouseButton1Click:Connect(function() print("click") end)
        b.Activated:Connect(function(input,n) if input.UserInputType==Enum.UserInputType.MouseButton1 and n==1 then print("activate") end end)
        game:GetService("UserInputService").InputBegan:Connect(function(_, used) if not used then print("world") end end)
    "#,"probe",None).unwrap();
    game
}
fn frame(ctx: &Context, g: &Game, x: f32, press: Option<bool>, focused: bool) -> bool {
    let pos = pos2(x, 20.);
    let mut raw = RawInput {
        focused,
        ..Default::default()
    };
    raw.events.push(Event::PointerMoved(pos));
    if let Some(pressed) = press {
        raw.events.push(Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        });
    }
    let mut consumed = false;
    let _ = ctx.run(raw, |ctx| {
        egui::CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                let (resp, painter) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                let screen = update(
                    ui,
                    &resp,
                    &g.runtime,
                    if press == Some(true) {
                        egui::vec2(40., 0.)
                    } else {
                        egui::Vec2::ZERO
                    },
                );
                consumed = screen.consumed;
                sentez_render::gui::paint_elements(
                    &painter,
                    resp.rect,
                    &g.dm.borrow(),
                    &screen.elements,
                );
            });
    });
    consumed
}
#[test]
fn prompt_panel_paints_and_captures_only_the_default_style() {
    let g = game();
    g.runtime.viewport(800., 600., 0., 0., 0.).unwrap();
    script(
        &g,
        r#"
local root = game.Players.LocalPlayer.Character.PrimaryPart
local cam = workspace.CurrentCamera
cam.CameraType = Enum.CameraType.Scriptable
cam.CFrame = CFrame.new(root.Position + Vector3.new(0, 2, 10))
local part=Instance.new("Part",workspace)
part.Anchored=true
part.CanCollide=false
part.Position=root.Position + Vector3.new(0,2,0)
local p=Instance.new("ProximityPrompt",part)
p.RequiresLineOfSight=false
p.Triggered:Connect(function() print("prompt") end)
_G.prompt=p
"#,
    );
    g.tick(0.016);
    let rect = egui::Rect::from_min_size(pos2(10., 20.), egui::vec2(800., 600.));
    let screen = Screen {
        prompts: prompts::panels(&g.runtime, rect),
        ..Default::default()
    };
    let id = prompts::hit(&screen.prompts, rect.center()).unwrap();
    let ctx = Context::default();
    let output = ctx.run(RawInput::default(), |ctx| {
        screen.paint_interactions(&ctx.debug_painter())
    });
    assert!(!output.shapes.is_empty());
    g.runtime.prompt_pointer(id, true).unwrap();
    g.runtime.prompt_pointer(id, false).unwrap();
    assert!(logs(&g).iter().any(|s| s == "prompt"));
    script(&g, "_G.prompt.Style=Enum.ProximityPromptStyle.Custom");
    g.tick(0.016);
    assert!(prompts::panels(&g.runtime, rect).is_empty());
}

#[test]
fn scroll_threshold_crossed_on_release_cancels_click() {
    let g = game();
    script(
        &g,
        r#"
        local gui=game.Players.LocalPlayer.PlayerGui.ScreenGui
        local b=gui.Counter
        local frame=Instance.new("ScrollingFrame")
        frame.Size=UDim2.fromOffset(300,100)
        frame.CanvasSize=UDim2.fromOffset(600,100)
        frame.Parent=gui
        b.Parent=frame
        b.Size=UDim2.fromOffset(200,60)
        b.Position=UDim2.fromOffset(0,0)
    "#,
    );
    let ctx = Context::default();
    frame(&ctx, &g, 90., None, true);
    assert!(frame(&ctx, &g, 90., Some(true), true));
    assert!(frame(&ctx, &g, 20., Some(false), true));
    g.tick(0.016);
    assert!(!logs(&g)
        .iter()
        .any(|l| matches!(l.as_str(), "click" | "activate" | "world")));
}

fn logs(game: &Game) -> Vec<String> {
    game.log.lines().into_iter().map(|l| l.text).collect()
}
fn count(g: &Game) -> String {
    let dm = g.dm.borrow();
    let root = gui::screens(&dm, true)[0];
    let id = dm
        .find_first_child_of_class(root, names::TextButton)
        .unwrap();
    dm.property(id, names::Text)
        .unwrap()
        .as_str()
        .unwrap()
        .to_owned()
}
#[test]
fn gui_press_is_processed_before_release() {
    let g = game();
    let ctx = Context::default();
    script(
        &g,
        r#"
        game:GetService("UserInputService").InputBegan:Connect(function(input, used)
            if used == true and input.UserInputType == Enum.UserInputType.MouseButton1
                and input.UserInputState == Enum.UserInputState.Begin then print("processed") end
        end)"#,
    );
    frame(&ctx, &g, 20., None, true);
    assert!(frame(&ctx, &g, 20., Some(true), true));
    assert_eq!(logs(&g), ["processed"]);
    frame(&ctx, &g, 20., Some(false), true);
    assert_eq!(logs(&g), ["processed", "click", "activate"]);
}

#[test]
fn counter_once_per_play() {
    let ctx = Context::default();
    for _ in 0..2 {
        let g = game();
        frame(&ctx, &g, 20., None, true);
        assert!(frame(&ctx, &g, 20., Some(true), true), "{:?}", logs(&g));
        assert!(frame(&ctx, &g, 20., Some(false), true));
        assert_eq!(logs(&g), ["click", "activate"]);
        assert_eq!(count(&g), "1");
    }
}

fn script(g: &Game, body: &str) {
    g.runtime
        .run_source(
            &format!("local b=game.Players.LocalPlayer.PlayerGui.ScreenGui.Counter\n{body}"),
            "setup",
            None,
        )
        .unwrap();
}
#[test]
fn cancel_held_button() {
    for action in ["hide", "destroy", "blur", "outside"] {
        let ctx = Context::default();
        let g = game();
        frame(&ctx, &g, 20., None, true);
        assert!(frame(&ctx, &g, 20., Some(true), true));
        match action {
            "hide" => script(&g, "b.Visible=false"),
            "destroy" => script(&g, "b:Destroy()"),
            _ => {}
        }
        frame(&ctx, &g, 20., None, action != "blur");
        if action == "hide" {
            script(&g, "b.Visible=true");
        }
        frame(
            &ctx,
            &g,
            if action == "outside" { 240. } else { 20. },
            Some(false),
            true,
        );
        assert!(logs(&g).is_empty(), "{action}: {:?}", logs(&g));
    }
}
#[test]
fn active_overlay_blocks_both_button_and_world_until_deactivated() {
    let ctx = Context::default();
    let g = game();
    script(
        &g,
        r#"local cover=Instance.new("Frame")
        cover.Name="Cover"
        cover.Size=b.Size
        cover.ZIndex=10
        cover.Active=true
        cover.Parent=b.Parent"#,
    );
    frame(&ctx, &g, 20., None, true);
    assert!(frame(&ctx, &g, 20., Some(true), true));
    assert!(frame(&ctx, &g, 20., Some(false), true));
    assert!(logs(&g).is_empty());
    script(&g, "b.Parent.Cover.Active=false");
    frame(&ctx, &g, 20., Some(true), true);
    frame(&ctx, &g, 20., Some(false), true);
    assert_eq!(logs(&g), ["click", "activate"]);
}

#[test]
fn overlap_only_top_active_button() {
    let ctx = Context::default();
    let g = game();
    script(
        &g,
        r#"local top=Instance.new("TextButton")
 top.Name="Top"
 top.Size=b.Size
 top.ZIndex=10
 top.Parent=b.Parent
 top.Activated:Connect(function() print("top") end)"#,
    );
    frame(&ctx, &g, 20., None, true);
    for i in 0..2 {
        if i == 1 {
            script(&g, "b.Parent.Top.Active=false");
        }
        assert!(frame(&ctx, &g, 20., Some(true), true));
        assert!(frame(&ctx, &g, 20., Some(false), true));
    }
    assert_eq!(logs(&g), ["top", "click", "activate"]);
    assert_eq!(count(&g), "1");
}
#[test]
fn clipped_or_hidden_press_reaches_world() {
    for body in [
        "b.Visible=false",
        r#"local f=Instance.new("Frame")
 f.ClipsDescendants=true
 f.Size=UDim2.fromOffset(10,60)
 f.Parent=b.Parent
 b.Parent=f"#,
    ] {
        let g = game();
        script(&g, body);
        let ctx = Context::default();
        frame(&ctx, &g, 20., None, true);
        assert!(!frame(&ctx, &g, 20., Some(true), true));
        frame(&ctx, &g, 20., Some(false), true);
        assert_eq!(logs(&g), ["world"]);
    }
}

#[test]
fn captured_press_blocks_camera_motion() {
    let yaw = |x| {
        let g = game();
        let ctx = Context::default();
        frame(&ctx, &g, 20., None, true);
        if let Some(x) = x {
            frame(&ctx, &g, x, Some(true), true);
        }
        g.tick(1. / 60.);
        let camera = crate::play::camera::game_camera(&g.dm.borrow()).unwrap();
        camera.yaw
    };
    let baseline = yaw(None);
    assert_eq!(yaw(Some(20.)), baseline);
    assert_ne!(yaw(Some(240.)), baseline);
}

#[test]
fn ctrl_held_still_delivers_movement_and_jump() {
    let game = game();
    game.runtime
        .run_source(
            r#"game:GetService("UserInputService").InputBegan:Connect(function(input)
                if input.UserInputType == Enum.UserInputType.Keyboard then print(input.KeyCode.Name) end
            end)"#,
            "keys",
            None,
        )
        .unwrap();
    let ctx = Context::default();
    for key in [egui::Key::W, egui::Key::Space] {
        let raw = RawInput {
            focused: true,
            modifiers: egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            events: vec![Event::Key {
                key,
                physical_key: Some(key),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::CTRL | egui::Modifiers::COMMAND,
            }],
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (resp, _) =
                    ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                update(ui, &resp, &game.runtime, egui::Vec2::ZERO);
            });
        });
    }
    let lines = logs(&game);
    assert!(lines.iter().any(|l| l == "W"), "{lines:?}");
    assert!(lines.iter().any(|l| l == "Space"), "{lines:?}");
}

#[test]
fn focus_loss_releases_held_keys_once() {
    let ctx = Context::default();
    let g = game();
    g.runtime
        .run_source(
            r#"
        local uis=game:GetService("UserInputService")
        uis.InputEnded:Connect(function(i) if i.KeyCode==Enum.KeyCode.W then print("up") end end)
        uis.WindowFocusReleased:Connect(function() print("lost") end)
        uis.WindowFocused:Connect(function() print("gained") end)
    "#,
            "focus probe",
            None,
        )
        .unwrap();
    frame(&ctx, &g, 240., None, true);
    g.runtime
        .input("Keyboard", "W", "Begin", 0., 0., 0.)
        .unwrap();
    for _ in 0..3 {
        frame(&ctx, &g, 240., None, false);
    }
    let lines = logs(&g);
    assert_eq!(
        lines.iter().filter(|l| *l == "lost").count(),
        1,
        "{lines:?}"
    );
    assert_eq!(lines.iter().filter(|l| *l == "up").count(), 1, "{lines:?}");
    assert!(!lines.iter().any(|l| l == "gained"), "{lines:?}");
    for _ in 0..3 {
        frame(&ctx, &g, 240., None, true);
    }
    let lines = logs(&g);
    assert_eq!(
        lines.iter().filter(|l| *l == "gained").count(),
        1,
        "{lines:?}"
    );
}

/// One frame with an egui text field beside the viewport; `typing` gives it keyboard focus.
fn field_frame(ctx: &Context, g: &Game, typing: bool, focused: bool, keys: &[(egui::Key, bool)]) {
    let raw = RawInput {
        focused,
        events: keys
            .iter()
            .map(|&(key, pressed)| Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .collect(),
        ..Default::default()
    };
    let _ = ctx.run(raw, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let mut text = String::new();
            let field = ui.text_edit_singleline(&mut text);
            if typing {
                field.request_focus();
            } else {
                field.surrender_focus();
            }
            let (resp, _) = ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
            update(ui, &resp, &g.runtime, egui::Vec2::ZERO);
        });
    });
}

#[test]
fn a_tap_between_frames_reaches_actions_once_unless_typing() {
    let g = game();
    g.runtime.run_source(
        r#"
        local a = game:GetService("ContextActionService")
        a:SetInputBinding("Menu", "E", "Accept")
        a:SetInputContext("Menu")
        a.ActionChanged:Connect(function(name, down) print(name .. tostring(down)) end)
        "#,
        "actions",
        None,
    ).unwrap();
    let ctx = Context::default();
    let tap = [(egui::Key::E, true), (egui::Key::E, false)];
    field_frame(&ctx, &g, false, true, &tap);
    field_frame(&ctx, &g, true, true, &tap);
    field_frame(&ctx, &g, false, true, &[]);
    let actions: Vec<_> = logs(&g).into_iter().filter(|s| s.starts_with("Accept")).collect();
    assert_eq!(actions, ["Accepttrue", "Acceptfalse"]);
}

#[test]
fn typing_holds_keys_back_without_releasing_window_focus() {
    let g = game();
    g.runtime
        .run_source(
            r#"
        local uis = game:GetService("UserInputService")
        uis.WindowFocusReleased:Connect(function() print("window lost") end)
        uis.WindowFocused:Connect(function() print("window back") end)
        uis.InputBegan:Connect(function(input) print("began " .. input.KeyCode.Name) end)
        uis.InputEnded:Connect(function(input) print("ended " .. input.KeyCode.Name) end)
    "#,
            "probe",
            None,
        )
        .unwrap();
    let ctx = Context::default();
    use egui::Key::{Enter, A, W};
    field_frame(&ctx, &g, false, true, &[]);
    field_frame(&ctx, &g, false, true, &[(W, true)]);
    // The field takes focus: the held key ends once and nothing else reaches the game.
    field_frame(&ctx, &g, true, true, &[]);
    field_frame(&ctx, &g, true, true, &[(W, false), (A, true)]);
    field_frame(&ctx, &g, true, true, &[(A, false), (Enter, true)]);
    // The key that closed the field stays out until it is released.
    field_frame(&ctx, &g, false, true, &[]);
    field_frame(&ctx, &g, false, true, &[(Enter, false)]);
    let ours: Vec<_> = logs(&g).into_iter().filter(|l| l != "world").collect();
    assert_eq!(ours, ["began W", "ended W"]);
    // Losing the window while typing is still reported.
    field_frame(&ctx, &g, true, false, &[]);
    field_frame(&ctx, &g, true, false, &[]);
    field_frame(&ctx, &g, true, true, &[]);
    let ours: Vec<_> = logs(&g)
        .into_iter()
        .filter(|l| l.starts_with("window"))
        .collect();
    assert_eq!(ours, ["window lost", "window back"]);
}

#[test]
fn typing_continues_from_text_a_script_rewrote() {
    let ctx = Context::default();
    let g = game();
    script(
        &g,
        r#"b.Visible = false
        local box = Instance.new("TextBox")
        box.Name = "Digits"
        box.Size = b.Size
        box.Position = b.Position
        box.Parent = b.Parent
        box:GetPropertyChangedSignal("Text"):Connect(function()
            if box.Text == "a" then box.Text = "x" end
        end)
        box.FocusLost:Connect(function() print("[" .. box.Text .. "]") end)"#,
    );
    let mut field = TextBoxInput::default();
    let mut step = |events: Vec<Event>| {
        let raw = RawInput {
            focused: true,
            events,
            ..Default::default()
        };
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let (resp, painter) =
                        ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                    let screen = update(ui, &resp, &g.runtime, egui::Vec2::ZERO);
                    field.show(ui, &resp, &g.runtime, &screen.elements, &painter);
                });
        });
        g.tick(0.016);
    };
    let click = |x: f32| {
        let pos = pos2(x, 20.);
        [true, false].map(|pressed| {
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ]
        })
    };
    step(Vec::new());
    for events in click(20.) {
        step(events);
    }
    step(Vec::new());
    for typed in ["a", "1"] {
        step(vec![Event::Text(typed.into())]);
    }
    for events in click(240.) {
        step(events);
    }
    step(Vec::new());
    assert!(logs(&g).contains(&"[x1]".to_owned()), "{:?}", logs(&g));
}

/// A `TextBox` to the right of the counter button, printing what the game is told about presses.
fn text_box_probe(g: &Game, extra: &str) {
    script(
        g,
        &format!(
            r#"local box = Instance.new("TextBox")
        box.Name = "Box"
        box.Position = UDim2.fromOffset(220, 0)
        box.Size = UDim2.fromOffset(100, 60)
        box.Parent = b.Parent
        box.Focused:Connect(function() print("focused") end)
        game:GetService("UserInputService").InputBegan:Connect(function(input, used)
            if used and input.UserInputType == Enum.UserInputType.MouseButton1 then print("processed") end
        end)
        {extra}"#
        ),
    );
}

#[test]
fn text_box_press_is_processed_by_the_gui() {
    let ctx = Context::default();
    let g = game();
    text_box_probe(&g, "");
    frame(&ctx, &g, 240., None, true);
    assert!(frame(&ctx, &g, 240., Some(true), true), "{:?}", logs(&g));
    assert!(frame(&ctx, &g, 240., Some(false), true));
    assert_eq!(logs(&g), ["processed"]);
}

#[test]
fn button_release_reports_input_ended_as_processed() {
    let ctx = Context::default();
    let g = game();
    script(
        &g,
        r#"game:GetService("UserInputService").InputEnded:Connect(function(input, used)
            if input.UserInputType == Enum.UserInputType.MouseButton1 then print("ended " .. tostring(used)) end
        end)"#,
    );
    // Released on the button, then dragged off it before the release.
    for release_at in [20., 240.] {
        frame(&ctx, &g, 20., None, true);
        frame(&ctx, &g, 20., Some(true), true);
        frame(&ctx, &g, release_at, Some(false), true);
    }
    assert_eq!(logs(&g), ["ended true", "click", "activate", "ended true"]);
}

/// Clicks at `x` with the TextBox field taking part, as Studio and the Player run it.
fn click_with_field(ctx: &Context, g: &Game, field: &mut TextBoxInput, x: f32) {
    let pos = pos2(x, 20.);
    for press in [None, Some(true), Some(false), None] {
        let mut raw = RawInput {
            focused: true,
            ..Default::default()
        };
        raw.events.push(Event::PointerMoved(pos));
        if let Some(pressed) = press {
            raw.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        let _ = ctx.run(raw, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let (resp, painter) =
                        ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                    let screen = update(ui, &resp, &g.runtime, egui::Vec2::ZERO);
                    field.show(ui, &resp, &g.runtime, &screen.elements, &painter);
                });
        });
        g.tick(0.016);
    }
}

#[test]
fn label_drawn_over_a_text_box_does_not_block_focus() {
    let ctx = Context::default();
    let g = game();
    text_box_probe(
        &g,
        r#"local icon = Instance.new("TextLabel")
        icon.Size = UDim2.fromScale(1, 1)
        icon.Parent = box"#,
    );
    click_with_field(&ctx, &g, &mut TextBoxInput::default(), 240.);
    assert_eq!(logs(&g), ["processed", "focused"]);
}

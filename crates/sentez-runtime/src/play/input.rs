use super::key_gate::KeyGate;
use egui::{Event, PointerButton, Response, Ui};
use sentez_dom::gui::{self, Element};
use sentez_luau::LuauRuntime;
use sentez_types::{names, InstanceId, Vector2};
use serde::Deserialize;
use std::collections::HashSet;
use std::{collections::HashMap, sync::LazyLock};

mod gui_button;
#[cfg(windows)]
mod gamepad;
mod prompts;
pub(super) use gui_button::Targets;

const PRIMARY: &str = "MouseButton1";
const UNKNOWN: &str = "Unknown";
const END: &str = "End";
/// `focus_input` in data/config/player/player.toml.
const FOCUS: &str = "Focus";
const SHIFT_KEY: &str = "LeftShift";

static KEY_ALIASES: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    #[derive(Deserialize)]
    struct File {
        key_aliases: HashMap<String, String>,
    }
    toml::from_str::<File>(include_str!("../../../../data/config/player/player.toml"))
        .map(|f| f.key_aliases)
        .unwrap_or_default()
});

fn key_code(key: egui::Key) -> String {
    let name = format!("{key:?}");
    KEY_ALIASES.get(&name).cloned().unwrap_or(name)
}

/// End held inputs when a viewport disappears before receiving key-up events.
pub fn deactivate(ctx: &egui::Context, id: egui::Id, runtime: Option<&LuauRuntime>) {
    let lost_id = id.with("focus_lost");
    if ctx.data(|d| d.get_temp::<bool>(lost_id)).is_none() {
        release(ctx, id, runtime, egui::Vec2::ZERO);
    }
    // A stopped game must not greet the next one with `WindowFocused`.
    ctx.data_mut(|d| match runtime {
        Some(_) => d.insert_temp(lost_id, true),
        None => d.remove::<bool>(lost_id),
    });
}

fn release(ctx: &egui::Context, id: egui::Id, runtime: Option<&LuauRuntime>, pt: egui::Vec2) {
    #[cfg(windows)]
    gamepad::release(ctx, id, runtime);
    let released = ctx.data_mut(|d| {
        d.remove::<Capture>(id);
        d.remove::<gui::Drag>(id.with("scroll_drag"));
        d.get_temp_mut_or_default::<KeyGate<String>>(id.with("key_gate"))
            .reset()
    });
    if let Some(rt) = runtime {
        for (key, _) in released {
            let _ = rt.input("Keyboard", &key, END, pt.x, pt.y, 0.);
        }
        let _ = rt.input(sentez_types::names::Blur, "", END, pt.x, pt.y, 0.);
    }
}

#[derive(Clone, Default)]
struct Capture {
    held: bool,
    game_down: bool,
    prompt: Option<InstanceId>,
    target: Option<InstanceId>,
}
#[derive(Default)]
pub struct Screen {
    prompts: Vec<prompts::Panel>,
    icon: Option<(egui::Pos2, egui::TextureHandle)>,
    pub elements: Vec<Element>,
    pub consumed: bool,
}

pub fn update(ui: &Ui, resp: &Response, rt: &LuauRuntime, look: egui::Vec2) -> Screen {
    update_with_tool(ui, resp, rt, look, false)
}

pub fn update_with_tool(
    ui: &Ui,
    resp: &Response,
    rt: &LuauRuntime,
    look: egui::Vec2,
    tool: bool,
) -> Screen {
    let rect = resp.rect;
    let size = Vector2::new(rect.width(), rect.height());
    let elements = {
        let mut dm = rt.data_model().borrow_mut();
        let screens = gui::screens(&dm, true);
        sentez_render::gui::layout_gui(ui.ctx(), &mut dm, &screens, size)
    };
    let mut screen = Screen {
        elements,
        prompts: prompts::panels(rt, rect),
        icon: None,
        consumed: false,
    };
    let targets = Targets::new(&rt.data_model().borrow(), &screen.elements);
    // A text field has the keyboard. The window itself is still focused and the mouse still plays.
    let typing = ui.memory(|m| m.focused().is_some_and(|id| id != resp.id));
    let (mut events, delta, wheel, focus, pt) = ui.input(|i| {
        (
            i.events.clone(),
            i.pointer.motion().unwrap_or_else(|| i.pointer.delta()),
            i.raw_scroll_delta.y,
            i.focused,
            i.pointer.hover_pos().unwrap_or(rect.center()) - rect.min,
        )
    });
    let send = |kind: &str, key: &str, state: &str, z: f32| {
        let _ = rt.input(kind, key, state, pt.x, pt.y, z);
    };
    // Releasing once per loss keeps `WindowFocusReleased` from firing every frame.
    let lost_id = resp.id.with("focus_lost");
    if !focus {
        if ui.data(|d| d.get_temp::<bool>(lost_id)).is_none() {
            if ui
                .data(|d| d.get_temp::<Capture>(resp.id))
                .is_some_and(|c| c.game_down)
            {
                send(PRIMARY, UNKNOWN, END, 0.);
            }
            release(ui.ctx(), resp.id, Some(rt), pt);
            ui.data_mut(|d| d.insert_temp(lost_id, true));
        }
        return screen;
    }
    if ui.data(|d| d.get_temp::<bool>(lost_id)).is_some() {
        ui.data_mut(|d| d.remove::<bool>(lost_id));
        send(FOCUS, "", END, 0.);
    }
    let mut capture = ui
        .data(|d| d.get_temp::<Capture>(resp.id))
        .unwrap_or_default();
    capture.target = capture.target.filter(|id| targets.contains(*id));
    if tool {
        if capture.game_down {
            send(PRIMARY, UNKNOWN, END, 0.);
        }
        capture = Capture::default();
        events.retain(|e| {
            !matches!(
                e,
                Event::PointerButton {
                    button: PointerButton::Primary,
                    ..
                }
            )
        });
    }
    screen.consumed = capture.held || capture.prompt.is_some();
    let drag_id = resp.id.with("scroll_drag");
    let mut drag: Option<gui::Drag> = ui.data(|d| d.get_temp(drag_id));
    if tool {
        drag = None;
    }
    // Resolve movement before release, including coalesced move/up events.
    events.retain(|event| {
        let inside =
            || ui.rect_contains_pointer(rect) || resp.is_pointer_button_down_on() || resp.clicked();
        let mut release = false;
        let point = match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                ..
            } => {
                if !*pressed {
                    if let Some(id) = capture.prompt.take() {
                        let _ = rt.prompt_pointer(id, false);
                        screen.consumed = true;
                        return false;
                    }
                } else if inside() && !tool {
                    if let Some(id) = prompts::hit(&screen.prompts, *pos) {
                        capture.prompt = Some(id);
                        let _ = rt.prompt_pointer(id, true);
                        screen.consumed = true;
                        return false;
                    }
                }
                let local = *pos - rect.min;
                let point = Vector2::new(local.x, local.y);
                if *pressed {
                    drag = if inside() && rect.contains(*pos) {
                        gui::drag_start(&rt.data_model().borrow(), &screen.elements, point)
                    } else {
                        None
                    };
                } else {
                    release = true;
                }
                Some(point)
            }
            Event::PointerMoved(pos) if drag.is_some() => {
                let local = *pos - rect.min;
                Some(Vector2::new(local.x, local.y))
            }
            _ => None,
        };
        if let (Some(active), Some(point)) = (&mut drag, point) {
            if active.update(&mut rt.data_model().borrow_mut(), point) {
                capture.target = None;
                screen.consumed = true;
            }
        }
        if release {
            drag = None;
        }
        !gui_button::take(
            rt,
            &targets,
            rect,
            event,
            &mut capture,
            &mut screen.consumed,
            inside,
        )
    });
    ui.data_mut(|d| match drag {
        Some(drag) => d.insert_temp(drag_id, drag),
        None => d.remove::<gui::Drag>(drag_id),
    });
    ui.data_mut(|d| d.insert_temp(resp.id, capture.clone()));
    let look = if screen.consumed {
        egui::Vec2::ZERO
    } else {
        look
    };
    let wheel = if screen.consumed {
        f32::default()
    } else {
        wheel
    };
    // A wheel turn over a scrolling frame moves its canvas and never reaches the camera.
    let mut wheel = wheel;
    let turn = ui.input(|i| i.raw_scroll_delta);
    if turn != egui::Vec2::ZERO && resp.hovered() {
        let point = Vector2::new(pt.x, pt.y);
        let by = Vector2::new(-turn.x, -turn.y);
        if gui::scroll(
            &mut rt.data_model().borrow_mut(),
            &screen.elements,
            point,
            by,
        ) {
            wheel = 0.;
        }
    }
    let _ = rt.viewport(rect.width(), rect.height(), look.x, look.y, 0.);
    let phase = |down| if down { "Begin" } else { END };
    let (down, pressed, blocked) = ui.input(|i| {
        let mut down: HashSet<String> = i.keys_down.iter().map(|k| key_code(*k)).collect();
        if i.modifiers.shift {
            down.insert(SHIFT_KEY.to_owned());
        }
        if i.modifiers.ctrl {
            down.insert(sentez_dom::input_actions::DEVICES.control.clone());
        }
        let pressed: HashSet<String> = i
            .events
            .iter()
            .filter_map(|e| match e {
                Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    ..
                } => Some(key_code(*key)),
                _ => None,
            })
            .collect();
        (
            down,
            pressed,
            super::key_gate::blocks_play_input(&i.modifiers),
        )
    });
    let mut pressed = pressed;
    if down.contains(SHIFT_KEY) {
        pressed.insert(SHIFT_KEY.to_owned());
    }
    let control = &sentez_dom::input_actions::DEVICES.control;
    if down.contains(control) {
        pressed.insert(control.clone());
    }
    let gate_id = resp.id.with("key_gate");
    let transitions = ui.data_mut(|d| {
        d.get_temp_mut_or_default::<KeyGate<String>>(gate_id).step(
            &down,
            &pressed,
            blocked || typing,
        )
    });
    for (key, state) in transitions {
        send("Keyboard", &key, phase(state), 0.);
    }
    #[cfg(windows)]
    gamepad::update(ui.ctx(), resp.id, rt, typing || blocked);
    for event in events {
        match event {
            Event::PointerButton {
                button, pressed, ..
            } if resp.hovered() || !pressed => {
                let kind = match button {
                    PointerButton::Primary => PRIMARY,
                    PointerButton::Secondary => "MouseButton2",
                    PointerButton::Middle => &sentez_dom::input_actions::DEVICES.middle,
                    _ => continue,
                };
                if button == PointerButton::Primary {
                    if !pressed && !capture.game_down {
                        continue;
                    }
                    capture.game_down = pressed;
                    ui.data_mut(|d| d.insert_temp(resp.id, capture.clone()));
                }
                send(kind, UNKNOWN, phase(pressed), 0.);
            }
            _ => {}
        }
    }
    let over_prompt = prompts::hit(&screen.prompts, rect.min + pt).is_some();
    let world = resp.hovered() && !screen.consumed && !over_prompt && !tool;
    if resp.hovered() && !screen.consumed {
        if world && delta != egui::Vec2::ZERO {
            send("MouseMovement", UNKNOWN, "Change", 0.);
        }
        if wheel != 0. {
            send("MouseWheel", UNKNOWN, "Change", wheel);
        }
    }
    let cursor = rt.detector_cursor(
        world.then_some(Vector2::new(pt.x, pt.y)),
        delta == egui::Vec2::ZERO,
    );
    if resp.hovered() {
        let mut icon = if over_prompt {
            Some(egui::CursorIcon::PointingHand)
        } else {
            None
        };
        if matches!(rt.cursor(), Ok((false, _))) {
            icon = Some(egui::CursorIcon::None);
        } else if let Ok(Some(path)) = cursor {
            icon = Some(egui::CursorIcon::PointingHand);
            if path.starts_with(sentez_types::asset_id::project_prefix()) {
                if let Some(texture) = sentez_render::gui::project_texture(ui.ctx(), &path) {
                    screen.icon = Some((rect.min + pt, texture));
                    icon = Some(egui::CursorIcon::None);
                }
            }
        }
        if let Some(icon) = icon {
            ui.ctx().set_cursor_icon(icon);
        }
    }
    screen
}

#[cfg(test)]
mod tests;

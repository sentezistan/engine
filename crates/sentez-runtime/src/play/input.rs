use super::key_gate::KeyGate;
use egui::{Event, PointerButton, Response, Ui};
use sentez_luau::LuauRuntime;
use std::collections::HashSet;

const SHIFT_KEY: &str = "LeftShift";

/// End held inputs when a viewport disappears before receiving key-up events.
pub fn deactivate(ctx: &egui::Context, id: egui::Id, runtime: Option<&LuauRuntime>) {
    release(ctx, id, runtime, egui::Vec2::ZERO);
}

fn release(ctx: &egui::Context, id: egui::Id, runtime: Option<&LuauRuntime>, pt: egui::Vec2) {
    let released = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<KeyGate<String>>(id.with("key_gate"))
            .reset()
    });
    if let Some(rt) = runtime {
        for (key, _) in released {
            let _ = rt.input("Keyboard", &key, "End", pt.x, pt.y, 0.);
        }
        let _ = rt.input(sentez_types::names::Blur, "", "End", pt.x, pt.y, 0.);
    }
}

pub fn update(ui: &Ui, resp: &Response, rt: &LuauRuntime, look: egui::Vec2) {
    let rect = resp.rect;
    let blocked = ui.memory(|m| m.focused().is_some_and(|id| id != resp.id));
    let (events, delta, wheel, focus, pt) = ui.input(|i| {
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
    if blocked || !focus {
        release(ui.ctx(), resp.id, Some(rt), pt);
        return;
    }
    let _ = rt.viewport(
        rect.width(),
        rect.height(),
        look.x,
        look.y,
        if resp.hovered() { wheel } else { 0. },
    );
    let phase = |down| if down { "Begin" } else { "End" };
    let (down, pressed, blocked) = ui.input(|i| {
        let mut down: HashSet<String> = i.keys_down.iter().map(|k| format!("{k:?}")).collect();
        if i.modifiers.shift {
            down.insert(SHIFT_KEY.to_owned());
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
                } => Some(format!("{key:?}")),
                _ => None,
            })
            .collect();
        (
            down,
            pressed,
            super::key_gate::blocks_movement(&i.modifiers),
        )
    });
    let mut pressed = pressed;
    if down.contains(SHIFT_KEY) {
        pressed.insert(SHIFT_KEY.to_owned());
    }
    let gate_id = resp.id.with("key_gate");
    let transitions = ui.data_mut(|d| {
        d.get_temp_mut_or_default::<KeyGate<String>>(gate_id)
            .step(&down, &pressed, blocked)
    });
    for (key, state) in transitions {
        send("Keyboard", &key, phase(state), 0.);
    }
    for event in events {
        match event {
            Event::PointerButton {
                button, pressed, ..
            } if resp.hovered() || !pressed => {
                let kind = match button {
                    PointerButton::Primary => "MouseButton1",
                    PointerButton::Secondary => "MouseButton2",
                    _ => continue,
                };
                send(kind, "Unknown", phase(pressed), 0.);
            }
            _ => {}
        }
    }
    if resp.hovered() {
        if delta != egui::Vec2::ZERO {
            send("MouseMovement", "Unknown", "Change", 0.);
        }
        if wheel != 0. {
            send("MouseWheel", "Unknown", "Change", wheel);
        }
        if matches!(rt.cursor(), Ok((false, _))) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
        }
    }
}

//! First XInput controller. Ignore buttons already held on focus or connection.
use egui::{Context, Id};
use sentez_dom::input_actions::DEVICES;
use sentez_luau::LuauRuntime;
use std::time::{Duration, Instant};
use windows_sys::Win32::UI::Input::XboxController::{
    XInputGetState, XINPUT_GAMEPAD_TRIGGER_THRESHOLD, XINPUT_STATE,
};

#[derive(Clone, Default)]
struct Controller {
    connected: bool,
    suppressed: u32,
    held: u32,
    retry: Option<Instant>,
}

impl Controller {
    fn sample(&mut self, buttons: Option<u32>, blocked: bool) -> (u32, u32) {
        let down = buttons.unwrap_or_default();
        if !self.connected || blocked {
            self.suppressed = down;
        }
        self.connected = buttons.is_some();
        self.suppressed &= down;
        let before = self.held;
        self.held = down & !self.suppressed;
        (before & !self.held, self.held & !before)
    }
}

fn poll() -> Option<u32> {
    let mut state = XINPUT_STATE::default();
    // XInput writes one complete state to the supplied live stack slot.
    if unsafe { XInputGetState(0, &mut state) } != 0 {
        return None;
    }
    Some(buttons(state.Gamepad))
}

fn buttons(pad: windows_sys::Win32::UI::Input::XboxController::XINPUT_GAMEPAD) -> u32 {
    let pressed = |value: u8| u32::from(u16::from(value) > XINPUT_GAMEPAD_TRIGGER_THRESHOLD);
    u32::from(pad.wButtons)
        | (pressed(pad.bLeftTrigger) << u16::BITS)
        | (pressed(pad.bRightTrigger) << (u16::BITS + 1))
}

fn send(rt: &LuauRuntime, bits: u32, phase: &str) {
    if bits == 0 {
        return;
    }
    for (name, mask) in &DEVICES.buttons {
        if bits & mask != 0 {
            let _ = rt.input(&DEVICES.controller, name, phase, 0., 0., 0.);
        }
    }
}

pub(super) fn update(ctx: &Context, id: Id, rt: &LuauRuntime, blocked: bool) {
    let cached = ctx.data(|d| d.get_temp::<Controller>(id));
    let first = cached.is_none();
    let mut pad = cached.unwrap_or_default();
    let now = Instant::now();
    if pad.retry.is_some_and(|retry| now < retry) {
        return;
    }
    let was_connected = pad.connected;
    let (released, pressed) = pad.sample(poll(), blocked);
    pad.retry = (!pad.connected).then(|| now + Duration::from_millis(DEVICES.retry_ms));
    send(rt, released, &DEVICES.end);
    if first || pad.connected != was_connected {
        rt.gamepad_connection(pad.connected);
    }
    send(rt, pressed, &DEVICES.begin);
    ctx.data_mut(|d| d.insert_temp(id, pad));
}

pub(super) fn release(ctx: &Context, id: Id, rt: Option<&LuauRuntime>) {
    let pad = ctx.data_mut(|d| {
        let pad = d.get_temp::<Controller>(id);
        d.remove::<Controller>(id);
        pad
    });
    if let (Some(pad), Some(rt)) = (pad, rt) {
        send(rt, pad.held, &DEVICES.end);
    }
}

#[cfg(test)]
mod tests;

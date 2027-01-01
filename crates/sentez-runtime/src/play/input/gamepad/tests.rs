use super::*;

#[test]
fn triggers_are_independent_and_keep_digital_buttons() {
    use windows_sys::Win32::UI::Input::XboxController::{XINPUT_GAMEPAD, XINPUT_GAMEPAD_A};
    let threshold = u8::try_from(XINPUT_GAMEPAD_TRIGGER_THRESHOLD).unwrap();
    let mut pad = XINPUT_GAMEPAD {
        wButtons: XINPUT_GAMEPAD_A,
        bLeftTrigger: threshold,
        bRightTrigger: threshold + 1,
        ..Default::default()
    };
    let a = DEVICES.buttons["ButtonA"];
    assert_eq!(buttons(pad), a | DEVICES.buttons["ButtonR2"]);
    pad.bLeftTrigger = u8::MAX;
    pad.bRightTrigger = 0;
    assert_eq!(buttons(pad), a | DEVICES.buttons["ButtonL2"]);
}

#[test]
fn transitions_ignore_held_buttons_on_connect_focus_and_typing() {
    let mut pad = Controller::default();
    let a = DEVICES.buttons["ButtonA"];
    let b = DEVICES.buttons["ButtonB"];
    assert_eq!(pad.sample(Some(a), false), (0, 0));
    assert_eq!(pad.sample(Some(0), false), (0, 0));
    assert_eq!(pad.sample(Some(a), false), (0, a));
    assert_eq!(pad.sample(Some(a | b), false), (0, b));
    assert_eq!(pad.sample(Some(a | b), true), (a | b, 0));
    assert_eq!(pad.sample(Some(a), false), (0, 0));
    assert_eq!(pad.sample(Some(b), false), (0, b));
    assert_eq!(pad.sample(None, false), (b, 0));
    assert_eq!(pad.sample(None, false), (0, 0));
}

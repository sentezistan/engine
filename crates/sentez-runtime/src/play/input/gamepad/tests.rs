use super::*;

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

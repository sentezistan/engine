//! `GuiButton`: which elements take a click, and the press-release pair that fires it.

use super::*;
use sentez_dom::DataModel;

/// The laid out buttons that are both `Active` and `Interactable`.
pub(super) fn clickable(dm: &DataModel, elements: &[Element]) -> Vec<Element> {
    elements
        .iter()
        .filter(|e| {
            dm.is_a(e.id, names::GuiButton)
                && [names::Active, names::Interactable].iter().all(|key| {
                    dm.property(e.id, key)
                        .and_then(|v| v.as_bool())
                        .unwrap_or_default()
                })
        })
        .cloned()
        .collect()
}

/// Handles a primary button event; `true` when a button took it, so the game must not see it.
/// `inside` says whether a press belongs to this viewport.
pub(super) fn take(
    rt: &LuauRuntime,
    buttons: &[Element],
    rect: egui::Rect,
    event: &Event,
    capture: &mut Capture,
    consumed: &mut bool,
    inside: impl Fn() -> bool,
) -> bool {
    let Event::PointerButton {
        button: PointerButton::Primary,
        pos,
        pressed,
        ..
    } = event
    else {
        return false;
    };
    let local = *pos - rect.min;
    let point = Vector2::new(local.x, local.y);
    let hit = gui::hit(buttons, point);
    if *pressed {
        capture.target = hit.filter(|_| inside());
        capture.held = capture.target.is_some();
        *consumed |= capture.held;
        if capture.held {
            rt.button_press(PRIMARY, UNKNOWN, "Begin", point);
        }
        capture.held
    } else if capture.held {
        if let Some(id) = capture.target.filter(|id| Some(*id) == hit) {
            rt.button_click(id, PRIMARY, UNKNOWN, END, point);
        }
        *capture = Capture::default();
        true
    } else {
        false
    }
}

//! `GuiButton`: which elements take a click, and the press-release pair that fires it.

use super::*;
use sentez_dom::DataModel;

fn flag(dm: &DataModel, id: InstanceId, key: &str) -> bool {
    dm.property(id, key)
        .and_then(|v| v.as_bool())
        .unwrap_or_default()
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Button,
    TextBox,
    Blocker,
}

/// A single back-to-front stack prevents separate searches from bypassing overlays.
pub(in crate::play) struct Targets<'a>(Vec<(&'a Element, Role)>);

impl<'a> Targets<'a> {
    pub(in crate::play) fn new(dm: &DataModel, elements: &'a [Element]) -> Self {
        Self(
            elements
                .iter()
                .filter_map(|e| {
                    if !flag(dm, e.id, names::Active) {
                        return None;
                    }
                    let role = if !flag(dm, e.id, names::Interactable) {
                        Role::Blocker
                    } else if dm.is_a(e.id, names::GuiButton) {
                        Role::Button
                    } else if dm.is_a(e.id, names::TextBox) && flag(dm, e.id, names::TextEditable) {
                        Role::TextBox
                    } else {
                        Role::Blocker
                    };
                    Some((e, role))
                })
                .collect(),
        )
    }

    pub(in crate::play) fn text_box(&self, point: Vector2) -> Option<InstanceId> {
        self.hit(point)
            .and_then(|(id, role)| (role == Role::TextBox).then_some(id))
    }

    fn hit(&self, point: Vector2) -> Option<(InstanceId, Role)> {
        self.0
            .iter()
            .rev()
            .find(|(e, _)| e.covers(point))
            .map(|(e, role)| (e.id, *role))
    }

    pub(super) fn contains(&self, id: InstanceId) -> bool {
        self.0
            .iter()
            .any(|(e, role)| e.id == id && *role != Role::Blocker)
    }
}

/// Handles a primary button event; `true` when the GUI took it, so the game must not see it.
/// `inside` says whether a press belongs to this viewport.
pub(super) fn take(
    rt: &LuauRuntime,
    targets: &Targets<'_>,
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
    let hit = targets.hit(point);
    if *pressed {
        capture.held = hit.is_some() && inside();
        capture.target =
            hit.and_then(|(id, role)| (capture.held && role != Role::Blocker).then_some(id));
        *consumed |= capture.held;
        if capture.held {
            rt.button_press(PRIMARY, UNKNOWN, "Begin", point);
        }
        capture.held
    } else if capture.held {
        rt.button_press(PRIMARY, UNKNOWN, END, point);
        if let Some(id) = capture.target.filter(|id| Some((*id, Role::Button)) == hit) {
            rt.button_click(id, PRIMARY, UNKNOWN, END, point);
        }
        *capture = Capture::default();
        true
    } else {
        false
    }
}

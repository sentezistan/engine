//! `GuiButton`: which elements take a click, and the press-release pair that fires it.

use super::*;
use sentez_dom::DataModel;

fn flag(dm: &DataModel, id: InstanceId, key: &str) -> bool {
    dm.property(id, key)
        .and_then(|v| v.as_bool())
        .unwrap_or_default()
}

/// The laid out elements that can take a primary press.
pub(in crate::play) struct Targets {
    /// Buttons that are both `Active` and `Interactable`.
    buttons: Vec<Element>,
    /// Editable text boxes, and whatever `Active` element may cover one.
    cover: Vec<Element>,
    text_boxes: HashSet<InstanceId>,
}

impl Targets {
    pub(in crate::play) fn new(dm: &DataModel, elements: &[Element]) -> Self {
        let text_boxes: HashSet<InstanceId> = elements
            .iter()
            .map(|e| e.id)
            .filter(|id| dm.is_a(*id, names::TextBox) && flag(dm, *id, names::TextEditable))
            .collect();
        let buttons = elements
            .iter()
            .filter(|e| {
                dm.is_a(e.id, names::GuiButton)
                    && flag(dm, e.id, names::Active)
                    && flag(dm, e.id, names::Interactable)
            })
            .cloned()
            .collect();
        let cover = elements
            .iter()
            .filter(|e| text_boxes.contains(&e.id) || flag(dm, e.id, names::Active))
            .cloned()
            .collect();
        Self {
            buttons,
            cover,
            text_boxes,
        }
    }

    /// The text box a press at `point` lands in.
    pub(in crate::play) fn text_box(&self, point: Vector2) -> Option<InstanceId> {
        gui::hit(&self.cover, point).filter(|id| self.text_boxes.contains(id))
    }

    fn hit(&self, point: Vector2) -> Option<InstanceId> {
        self.text_box(point)
            .or_else(|| gui::hit(&self.buttons, point))
    }

    pub(super) fn contains(&self, id: InstanceId) -> bool {
        self.text_boxes.contains(&id) || self.buttons.iter().any(|b| b.id == id)
    }
}

/// Handles a primary button event; `true` when the GUI took it, so the game must not see it.
/// `inside` says whether a press belongs to this viewport.
pub(super) fn take(
    rt: &LuauRuntime,
    targets: &Targets,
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
        capture.target = hit.filter(|_| inside());
        capture.held = capture.target.is_some();
        *consumed |= capture.held;
        if capture.held {
            rt.button_press(PRIMARY, UNKNOWN, "Begin", point);
        }
        capture.held
    } else if capture.held {
        rt.button_press(PRIMARY, UNKNOWN, END, point);
        let clicked = capture.target.filter(|id| Some(*id) == hit);
        if let Some(id) = clicked.filter(|id| !targets.text_boxes.contains(id)) {
            rt.button_click(id, PRIMARY, UNKNOWN, END, point);
        }
        *capture = Capture::default();
        true
    } else {
        false
    }
}

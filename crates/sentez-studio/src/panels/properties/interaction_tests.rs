//! The panel driven through egui events.
use super::*;
use egui::{pos2, Event, Pos2, Shape};

struct Harness {
    ctx: egui::Context,
    panel: Properties,
}

impl Harness {
    fn new() -> Self {
        let ctx = egui::Context::default();
        crate::ui::install(&ctx);
        Self {
            ctx,
            panel: Properties::default(),
        }
    }

    fn frame(&mut self, s: &mut EditorSession, events: Vec<Event>) -> egui::FullOutput {
        let input = egui::RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(360., 900.))),
            ..Default::default()
        };
        self.ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| self.panel.show(ui, s));
        })
    }

    /// The centre of the painted text `needle`.
    fn find(&mut self, s: &mut EditorSession, needle: &str) -> Pos2 {
        fn walk(shape: &Shape, needle: &str) -> Option<Pos2> {
            match shape {
                Shape::Text(t) if t.galley.text() == needle => Some(t.pos + t.galley.size() / 2.),
                Shape::Vec(shapes) => shapes.iter().find_map(|s| walk(s, needle)),
                _ => None,
            }
        }
        self.frame(s, vec![]);
        let out = self.frame(s, vec![]);
        // The lowest match: the search box above may hold the same word.
        out.shapes
            .iter()
            .filter_map(|c| walk(&c.shape, needle))
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .unwrap_or_else(|| panic!("{needle} is not shown"))
    }
}

fn button(pos: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Default::default(),
    }
}

/// A selected part and the slider row of its `Transparency`, two points along the rail.
fn slider() -> (EditorSession, Harness, InstanceId, Pos2, Pos2) {
    let mut s = EditorSession::new();
    s.insert("Part");
    let id = s.primary().unwrap();
    s.history.clear();
    s.dirty = false;
    let mut h = Harness::new();
    h.panel.filter = "Transparency".into();
    let y = h.find(&mut s, "Transparency").y;
    (s, h, id, pos2(280., y), pos2(330., y))
}

fn transparency(s: &EditorSession, id: InstanceId) -> f64 {
    s.dm.borrow()
        .property(id, "Transparency")
        .and_then(|v| v.as_f64())
        .unwrap()
}

/// Longer than `edit_merge_ms`.
fn pause() {
    std::thread::sleep(std::time::Duration::from_millis(
        config::editor_defaults().edit_merge_ms + 100,
    ));
}

#[test]
fn a_slider_drag_with_a_pause_is_one_undo_step() {
    let (mut s, mut h, id, a, b) = slider();
    h.frame(&mut s, vec![Event::PointerMoved(a), button(a, true)]);
    h.frame(&mut s, vec![Event::PointerMoved(a + egui::vec2(15., 0.))]);
    let middle = transparency(&s, id);
    pause();
    h.frame(&mut s, vec![Event::PointerMoved(b)]);
    h.frame(&mut s, vec![button(b, false)]);
    let end = transparency(&s, id);
    assert!(0. < middle && middle < end, "{middle} {end}");
    s.undo();
    assert_eq!(transparency(&s, id), 0.);
    assert!(!s.history.can_undo() && !s.dirty);
    s.redo();
    assert_eq!(transparency(&s, id), end);
    // The next drag is a step of its own, however soon it starts.
    h.frame(&mut s, vec![Event::PointerMoved(a), button(a, true)]);
    h.frame(&mut s, vec![Event::PointerMoved(a - egui::vec2(10., 0.))]);
    h.frame(&mut s, vec![button(a - egui::vec2(10., 0.), false)]);
    assert_ne!(transparency(&s, id), end);
    s.undo();
    assert_eq!(transparency(&s, id), end);
}

#[test]
fn escape_returns_a_dragged_slider_to_its_old_value() {
    let (mut s, mut h, id, a, b) = slider();
    h.frame(&mut s, vec![Event::PointerMoved(a), button(a, true)]);
    h.frame(&mut s, vec![Event::PointerMoved(a + egui::vec2(15., 0.))]);
    assert_ne!(transparency(&s, id), 0.);
    let escape = Event::Key {
        key: egui::Key::Escape,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Default::default(),
    };
    h.frame(&mut s, vec![escape]);
    h.frame(&mut s, vec![Event::PointerMoved(b)]);
    h.frame(&mut s, vec![button(b, false)]);
    h.frame(&mut s, vec![]);
    assert_eq!(transparency(&s, id), 0.);
    assert!(!s.history.can_undo() && !s.history.can_redo() && !s.dirty);
}

#[test]
fn a_reference_picker_never_writes_to_a_newly_selected_object() {
    let mut s = EditorSession::new();
    let (first, second, workspace) = {
        let mut dm = s.dm.borrow_mut();
        let workspace = dm.find_service("Workspace").unwrap();
        let [a, b] = [(), ()].map(|_| {
            let id = dm.create("ObjectValue").unwrap();
            dm.set_parent(id, Some(workspace)).unwrap();
            dm.set_property(id, "Value", Variant::Ref(Some(workspace)))
                .unwrap();
            id
        });
        (a, b, workspace)
    };
    let mut h = Harness::new();
    s.selection = vec![first];
    h.frame(&mut s, vec![]);
    h.panel.reference = Some(ReferenceTarget::new(&s, "Value", "Instance"));
    let clear = h.find(&mut s, "nil (clear reference)");
    s.selection = vec![second];
    h.frame(&mut s, vec![]);
    h.frame(
        &mut s,
        vec![Event::PointerMoved(clear), button(clear, true)],
    );
    h.frame(&mut s, vec![button(clear, false)]);
    let value = |id| s.dm.borrow().property(id, "Value");
    assert_eq!(value(second), Some(Variant::Ref(Some(workspace))));
    assert_eq!(value(first), Some(Variant::Ref(Some(workspace))));
}

use super::*;
use egui::{pos2, Context, Event, RawInput};
use sentez_types::{InstanceId, UDim2};

#[derive(Default)]
struct Harness {
    editor: Editor,
    ctx: Context,
}
impl Harness {
    fn frame(
        &mut self,
        s: &mut EditorSession,
        p: Pos2,
        press: Option<bool>,
        escape: bool,
    ) -> Overlay {
        let mut events = vec![Event::PointerMoved(p)];
        if let Some(pressed) = press {
            events.push(Event::PointerButton {
                pos: p,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            });
        }
        if escape {
            events.push(Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            });
        }
        let raw = RawInput {
            events,
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 300.))),
            ..Default::default()
        };
        let mut overlay = Overlay::default();
        let _ = self.ctx.run(raw, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let (resp, painter) =
                        ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                    overlay = self.editor.update_blocked(&resp, s, false);
                    overlay.paint(&painter, resp.rect, s);
                });
        });
        overlay
    }
}
pub(super) fn fixture() -> (EditorSession, InstanceId) {
    let s = EditorSession::new();
    let mut dm = s.dm.borrow_mut();
    let root = dm.get_service(names::StarterGui).unwrap();
    let gui = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(gui, Some(root)).unwrap();
    let id = dm.create(names::TextButton).unwrap();
    dm.set_parent(id, Some(gui)).unwrap();
    dm.set_property(id, names::Size, Variant::UDim2(UDim2::new(0.25, 0, 0., 60)))
        .unwrap();
    dm.set_property(
        id,
        names::Position,
        Variant::UDim2(UDim2::new(0.5, 0, 0.5, 0)),
    )
    .unwrap();
    dm.set_property(
        id,
        names::AnchorPoint,
        Variant::Vector2(Vector2::new(0.5, 0.5)),
    )
    .unwrap();
    drop(dm);
    (s, id)
}
#[test]
fn constrained_resize_uses_padded_content_and_keeps_the_left_edge() {
    let (s, id) = fixture();
    let mut dm = s.dm.borrow_mut();
    let root = dm.parent(id).unwrap();
    let padding = dm.create(names::UIPadding).unwrap();
    dm.set_parent(padding, Some(root)).unwrap();
    dm.set_property(
        padding,
        names::PaddingLeft,
        Variant::UDim(sentez_types::UDim::new(0., 40)),
    )
    .unwrap();
    let yy = dm
        .db()
        .enum_info(names::SizeConstraint)
        .unwrap()
        .by_name("RelativeYY")
        .unwrap()
        .value;
    dm.set_property(
        id,
        names::SizeConstraint,
        Variant::Enum(sentez_types::EnumValue::new(names::SizeConstraint, yy)),
    )
    .unwrap();
    let view = Vector2::new(400., 300.);
    let items = gui::layout(&dm, &[root], view);
    drop(dm);
    let drag = Drag::begin(&s, items[0].clone(), Pos2::ZERO, egui::vec2(1., 0.)).unwrap();
    assert_eq!(drag.parent, egui::vec2(360., 300.));
    assert_eq!(drag.size_basis, egui::vec2(300., 300.));
    let next = drag.placement(pos2(36., 0.), Default::default());
    assert!((next.size.x.scale - 0.37).abs() < 0.0001);
    assert!((next.position.x.scale - 0.55).abs() < 0.0001);
    let preview = gui::layout_preview(&s.dm.borrow(), &[root], view, Some(next));
    assert!((preview[0].rect.min.x - items[0].rect.min.x).abs() < 0.01);
    assert!((preview[0].rect.max.x - items[0].rect.max.x - 36.).abs() < 0.01);
}

#[test]
fn root_rulers_include_top_bar_and_snap_to_viewport_center() {
    let (s, id) = fixture();
    let mut dm = s.dm.borrow_mut();
    let gui = dm.parent(id).unwrap();
    dm.set_property(gui, names::IgnoreGuiInset, Variant::Bool(false))
        .unwrap();
    let items = gui::layout(&dm, &[gui], Vector2::new(400., 300.));
    drop(dm);
    let view = Rect::from_min_size(pos2(61., 73.), egui::vec2(400., 300.));
    let t = snap::Targets::collect(&s, &items[0], &items, view);
    assert_eq!(t.parent, Some(view));
    let delta = view.center() - screen(items[0].rect, view.min).center();
    let mut guides = vec![];
    assert_eq!(
        t.align(
            delta + Vec2::splat(1.),
            Vec2::ZERO,
            egui::Modifiers::NONE,
            &mut guides
        ),
        delta
    );
    assert_eq!(guides.len(), 2);
}
fn prop(s: &EditorSession, id: InstanceId, key: &str) -> UDim2 {
    let Some(Variant::UDim2(v)) = s.dm.borrow().property(id, key) else {
        panic!()
    };
    v
}
#[test]
fn list_reorder_is_one_edit_and_grid_blocks_drag() {
    let (mut s, id) = fixture();
    let (other, list, parent) = {
        let mut dm = s.dm.borrow_mut();
        let parent = dm.parent(id).unwrap();
        let other = dm.create(names::Frame).unwrap();
        let list = dm.create(names::UIListLayout).unwrap();
        for child in [other, list] {
            dm.set_parent(child, Some(parent)).unwrap();
        }
        dm.set_property(id, names::LayoutOrder, Variant::Int(7))
            .unwrap();
        (other, list, parent)
    };
    assert!(matches!(layout(&s.dm.borrow(), id), Layout::List(_)));
    let d = Reorder {
        id,
        epoch: s.documents.epoch,
        origin: Pos2::ZERO,
        horizontal: layout(&s.dm.borrow(), id) == Layout::List(true),
        siblings: vec![
            (id, Rect::from_min_max(Pos2::ZERO, pos2(10., 10.))),
            (other, Rect::from_min_max(pos2(10., 10.), pos2(20., 20.))),
        ],
    };
    let (ids, _) = d.preview(pos2(15., 15.)).unwrap();
    assert_eq!(ids, [other, id]);
    d.commit(&mut s, &ids);
    assert_eq!(
        s.dm.borrow().property(id, names::LayoutOrder),
        Some(Variant::Int(1))
    );
    s.undo();
    assert_eq!(
        s.dm.borrow().property(id, names::LayoutOrder),
        Some(Variant::Int(7))
    );
    let mut dm = s.dm.borrow_mut();
    dm.set_parent(list, None).unwrap();
    let grid = dm.create(names::UIGridLayout).unwrap();
    dm.set_parent(grid, Some(parent)).unwrap();
    assert!(layout(&dm, id) == Layout::Grid);
}
#[test]
fn corner_modifiers_preserve_aspect_or_anchor() {
    let (s, id) = fixture();
    let drag = Drag {
        parent: egui::vec2(400., 300.),
        size_basis: egui::vec2(400., 300.),
        epoch: s.documents.epoch,
        start: Placement {
            id,
            position: prop(&s, id, names::Position),
            size: prop(&s, id, names::Size),
        },
        anchor: Vector2::new(0.5, 0.5),
        extent: egui::vec2(100., 60.),
        origin: Pos2::ZERO,
        edge: egui::vec2(1., 1.),
        anchor_origin: None,
        targets: None,
    };
    let result = drag.placement(pos2(50., 0.), egui::Modifiers::SHIFT);
    assert_eq!(result.size, UDim2::new(0.375, 0, 0., 90));
    let result = drag.placement(pos2(50., 0.), egui::Modifiers::CTRL);
    assert_eq!(result.size, UDim2::new(0.5, 0, 0., 60));
    assert_eq!(result.position, drag.start.position);
}
#[test]
fn inline_text_click_policy_cancel_and_undo() {
    let (mut s, id) = fixture();
    let original = s.dm.borrow().property(id, names::Text);
    assert!(GuiText::start(&s, id, false).is_none());
    let mut draft = GuiText::start(&s, id, true).unwrap();
    draft.field.text.push('!');
    draft.finish(&mut s, false);
    assert_eq!(s.dm.borrow().property(id, names::Text), original);
    let mut draft = GuiText::start(&s, id, true).unwrap();
    draft.field.text.push('!');
    draft.finish(&mut s, true);
    assert_ne!(s.dm.borrow().property(id, names::Text), original);
    s.undo();
    assert_eq!(s.dm.borrow().property(id, names::Text), original);
    let textbox = s.dm.borrow_mut().create(names::TextBox).unwrap();
    assert!(GuiText::start(&s, textbox, false).is_some());
}
#[test]
fn group_drag_previews_both_objects_and_undo_restores_both() {
    let (mut s, id) = fixture();
    let other = {
        let mut dm = s.dm.borrow_mut();
        let parent = dm.parent(id);
        let other = dm.create(names::Frame).unwrap();
        dm.set_parent(other, parent).unwrap();
        dm.set_property(
            other,
            names::Size,
            Variant::UDim2(UDim2::new(0., 40, 0., 40)),
        )
        .unwrap();
        dm.set_property(
            other,
            names::Position,
            Variant::UDim2(UDim2::new(0., 10, 0., 10)),
        )
        .unwrap();
        other
    };
    s.select(id, false);
    s.select(other, true);
    let mut h = Harness::default();
    let p = pos2(185., 150.);
    h.frame(&mut s, p, None, false);
    h.frame(&mut s, p, Some(true), false);
    let q = pos2(205., 150.);
    let preview = h.frame(&mut s, q, None, false);
    assert_eq!(preview.bounds(&s).unwrap().rect.min.x, 30.);
    assert_eq!(preview.bounds(&s).unwrap().rect.max.x, 270.);
    assert_eq!(prop(&s, other, names::Position).x.offset, 10);
    h.frame(&mut s, q, Some(false), false);
    assert_eq!(s.selection, vec![id, other]);
    assert_eq!(prop(&s, id, names::Position).x.scale, 0.55);
    assert_eq!(prop(&s, other, names::Position).x.offset, 30);
    s.undo();
    assert_eq!(prop(&s, id, names::Position).x.scale, 0.5);
    assert_eq!(prop(&s, other, names::Position).x.offset, 10);
}
#[test]
fn layout_cache_invalidates_on_edits_and_resize() {
    let (mut s, id) = fixture();
    let mut cache = cache::LayoutCache::default();
    let size = Vector2::new(400., 300.);
    let a = cache.layout(&s, size);
    assert!(Rc::ptr_eq(&a, &cache.layout(&s, size)));
    let b = cache.layout(&s, Vector2::new(600., 300.));
    assert!(!Rc::ptr_eq(&a, &b));
    s.set_property(id, names::Visible, Variant::Bool(false));
    let c = cache.layout(&s, Vector2::new(600., 300.));
    assert!(!c.iter().any(|e| e.id == id));
    s.undo();
    assert!(cache.layout(&s, size).iter().any(|e| e.id == id));
}
#[test]
fn anchor_drag_preserves_bounds_and_undo_restores_both_properties() {
    let (mut s, id) = fixture();
    let mut h = Harness::default();
    s.select(id, false);
    let p = pos2(200., 150.);
    let q = pos2(246., 135.);
    let before = h.frame(&mut s, p, None, false).selected(&s).unwrap().rect;
    let pos = prop(&s, id, names::Position);
    assert!(h.frame(&mut s, p, Some(true), false).anchor_hot);
    let preview = h.frame(&mut s, q, None, false);
    assert_eq!(preview.anchor, Some(Vector2::new(1., 0.25)));
    assert_eq!(prop(&s, id, names::Position), pos);
    h.frame(&mut s, q, Some(false), false);
    let after = h.frame(&mut s, q, None, false).selected(&s).unwrap().rect;
    assert_eq!(before, after);
    assert_eq!(
        s.dm.borrow().property(id, names::AnchorPoint),
        Some(Variant::Vector2(Vector2::new(1., 0.25)))
    );
    s.undo();
    assert_eq!(prop(&s, id, names::Position), pos);
    assert_eq!(
        s.dm.borrow().property(id, names::AnchorPoint),
        Some(Variant::Vector2(Vector2::new(0.5, 0.5)))
    );
}
#[test]
fn move_selects_and_escape_discards_preview() {
    let (mut s, id) = fixture();
    let mut h = Harness::default();
    let p = pos2(185., 150.);
    let q = pos2(225., 165.);
    h.frame(&mut s, p, None, false);
    assert!(h.frame(&mut s, p, Some(true), false).consumed);
    assert_eq!(s.primary(), Some(id));
    let original = prop(&s, id, names::Position);
    let preview = h.frame(&mut s, q, None, false);
    // Resolving a fractional scale back to pixels can round by one f32 step.
    let x = preview.selected(&s).unwrap().rect.min.x;
    let expected = 190.0_f32;
    assert!(
        (x - expected).abs() <= expected * f32::EPSILON,
        "preview x = {x}"
    );
    assert_eq!(prop(&s, id, names::Position), original);
    h.frame(&mut s, q, None, true);
    h.frame(&mut s, q, Some(false), false);
    assert_eq!(prop(&s, id, names::Position), original);
    assert!(!s.dirty);
    h.frame(&mut s, p, Some(true), false);
    h.frame(&mut s, q, Some(false), false);
    assert_eq!(prop(&s, id, names::Position), UDim2::new(0.6, 0, 0.55, 0));
    s.undo();
    assert_eq!(prop(&s, id, names::Position), original);
}
#[test]
fn resize_keeps_opposite_corner_and_records_one_edit() {
    let (mut s, id) = fixture();
    let mut h = Harness::default();
    s.select(id, false);
    let p = pos2(150., 120.);
    h.frame(&mut s, p, None, false);
    h.frame(&mut s, p, Some(true), false);
    h.frame(&mut s, pos2(125., 110.), None, false);
    let result = h.frame(&mut s, pos2(110., 90.), Some(false), false);
    let r = result.selected(&s).unwrap().rect;
    assert_eq!(r.min, Vector2::new(110., 90.));
    assert_eq!(r.max, Vector2::new(250., 180.));
    assert_eq!(prop(&s, id, names::Size), UDim2::new(0.35, 0, 0., 90));
    s.undo();
    assert_eq!(prop(&s, id, names::Position), UDim2::new(0.5, 0, 0.5, 0));
    assert_eq!(prop(&s, id, names::Size), UDim2::new(0.25, 0, 0., 60));
    s.redo();
    assert_eq!(prop(&s, id, names::Position), UDim2::new(0.45, 0, 0.45, 0));
}

#[test]
fn overlapping_handles_choose_the_nearest_then_the_first() {
    let points = [
        (Pos2::ZERO, egui::vec2(-1., 0.)),
        (egui::pos2(6., 0.), egui::vec2(1., 0.)),
    ];
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(5., 0.)),
        Some(egui::vec2(1., 0.))
    );
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(3., 0.)),
        Some(egui::vec2(-1., 0.))
    );
    assert_eq!(
        nearest_handle(points.into_iter(), egui::pos2(15., 0.)),
        Some(egui::vec2(1., 0.))
    );
}

#[test]
fn group_resize_scales_anchors_from_the_fixed_corner() {
    let (mut s, id) = fixture();
    let other = {
        let mut dm = s.dm.borrow_mut();
        let parent = dm.parent(id);
        let child = dm.create(names::Frame).unwrap();
        dm.set_parent(child, parent).unwrap();
        dm.set_property(
            child,
            names::Position,
            Variant::UDim2(UDim2::new(0., 50, 0., 120)),
        )
        .unwrap();
        dm.set_property(
            child,
            names::Size,
            Variant::UDim2(UDim2::new(0., 50, 0., 60)),
        )
        .unwrap();
        child
    };
    s.select(id, false);
    s.select(other, true);
    let mut h = Harness::default();
    let p = pos2(250., 180.);
    let out = h.frame(&mut s, p, None, false);
    let group = group::Group::begin(&s, &out, p, Vec2::splat(1.)).unwrap();
    let next = group.preview(pos2(450., 240.), egui::Modifiers::NONE);
    group.commit(&mut s, &next);
    assert_eq!(prop(&s, other, names::Size), UDim2::new(0., 100, 0., 120));
    assert_eq!(
        prop(&s, other, names::Position),
        UDim2::new(0., 50, 0., 120)
    );
    assert_eq!(prop(&s, id, names::Position), UDim2::new(0.875, 0, 0.6, 0));
    s.undo();
    assert_eq!(prop(&s, other, names::Size), UDim2::new(0., 50, 0., 60));
}
impl Harness {
    fn type_text(&mut self, s: &mut EditorSession, text: &str) {
        let raw = RawInput {
            events: vec![Event::Text(text.into())],
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(400., 300.))),
            ..Default::default()
        };
        let _ = self.ctx.run(raw, |ctx| {
            egui::CentralPanel::default()
                .frame(egui::Frame::none())
                .show(ctx, |ui| {
                    let (resp, painter) =
                        ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
                    let overlay = self.editor.update_blocked(&resp, s, false);
                    overlay.paint(&painter, resp.rect, s);
                    self.editor.show_inline(ui, s, resp.rect, &overlay);
                });
        });
    }

    /// Double-clicks `id`, which opens its text for editing, and types over it.
    fn edit_text(&mut self, s: &mut EditorSession, id: InstanceId, text: &str) {
        let out = self.frame(s, pos2(1., 1.), None, false);
        let at = out
            .elements
            .iter()
            .find(|e| e.id == id)
            .map(|e| screen(e.rect, Pos2::ZERO).center())
            .unwrap();
        for press in [None, Some(true), Some(false), Some(true), Some(false)] {
            self.frame(s, at, press, false);
        }
        self.type_text(s, "");
        self.type_text(s, text);
    }
}

#[test]
fn play_keeps_the_text_being_edited() {
    let (mut s, id) = fixture();
    let mut h = Harness::default();
    h.edit_text(&mut s, id, "Typed");
    assert_ne!(
        s.dm.borrow().property(id, names::Text),
        Some(Variant::String("Typed".into())),
        "still being edited"
    );
    s.play();
    h.frame(&mut s, pos2(1., 1.), None, false);
    assert_eq!(
        s.dm.borrow().property(id, names::Text),
        Some(Variant::String("Typed".into())),
        "the running game sees the text"
    );
    s.stop();
    assert_eq!(
        s.dm.borrow().property(id, names::Text),
        Some(Variant::String("Typed".into()))
    );
    assert!(s.dirty);
    s.undo();
    assert_ne!(
        s.dm.borrow().property(id, names::Text),
        Some(Variant::String("Typed".into()))
    );
}

#[test]
fn save_includes_the_text_being_edited_and_typing_continues() {
    let (mut s, id) = fixture();
    let mut h = Harness::default();
    h.edit_text(&mut s, id, "Typed");
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("gui.snplace");
    s.save_to(path.clone()).unwrap();
    assert!(std::fs::read_to_string(&path).unwrap().contains("Typed"));
    h.type_text(&mut s, " more");
    s.play();
    assert_eq!(
        s.dm.borrow().property(id, names::Text),
        Some(Variant::String("Typed more".into()))
    );
}

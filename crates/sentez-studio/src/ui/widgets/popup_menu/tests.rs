use super::*;
use egui::{Event, PointerButton, RawInput, Shape};

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::item("cut", "Cut", true).shortcut("Ctrl+X"),
        MenuEntry::item("paste", "Paste Into", true).shortcut("Ctrl+Shift+V"),
        MenuEntry::separator(),
        MenuEntry::sub("Insert", vec![MenuEntry::item("part", "Insert Part", true)]),
        MenuEntry::item("off", "Disabled", false),
    ]
}

struct Menu {
    ctx: Context,
    time: f64,
    chosen: Option<String>,
}

impl Menu {
    fn frame(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
        self.time += 0.05;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let chosen = &mut self.chosen;
        let out = self.ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let (_, resp) = ui.allocate_exact_size(egui::vec2(300.0, 20.0), Sense::click());
                if let Some(key) = popup_menu(&resp, entries) {
                    *chosen = Some(key);
                }
            });
        });
        let mut texts = Vec::new();
        for clipped in out.shapes {
            collect(&clipped.shape, &mut texts);
        }
        texts
    }

    fn button(&mut self, pos: Pos2, button: PointerButton) {
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button,
                pressed,
                modifiers: Default::default(),
            }]);
        }
    }

    fn hover(&mut self, pos: Pos2) -> Vec<(String, Rect)> {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![]);
        self.frame(vec![])
    }
}

fn collect(shape: &Shape, out: &mut Vec<(String, Rect)>) {
    match shape {
        Shape::Text(t) => out.push((
            t.galley.text().to_owned(),
            t.galley.rect.translate(t.pos.to_vec2()),
        )),
        Shape::Vec(v) => v.iter().for_each(|s| collect(s, out)),
        _ => {}
    }
}

fn find(texts: &[(String, Rect)], needle: &str) -> Option<Rect> {
    texts.iter().find(|t| t.0 == needle).map(|t| t.1)
}

#[test]
fn rows_align_and_submenus_open_beside_their_row_on_hover() {
    let mut menu = Menu {
        ctx: Context::default(),
        time: 0.0,
        chosen: None,
    };
    menu.frame(vec![]);
    menu.button(egui::pos2(40.0, 18.0), PointerButton::Secondary);
    let texts = menu.hover(egui::pos2(700.0, 500.0));
    let get = |t: &str| find(&texts, t).unwrap_or_else(|| panic!("{t} not drawn"));
    let (cut, insert) = (get("Cut"), get("Insert"));
    assert!((cut.left() - insert.left()).abs() < 0.5);
    assert!((get("Ctrl+X").right() - get("Ctrl+Shift+V").right()).abs() < 1.0);
    assert!(get("Ctrl+X").left() - cut.right() > widget_metrics().popup_column_gap);
    let outer = get("Ctrl+X").right() - cut.left() + 2.0 * (widget_metrics().popup_pad_x);
    assert!((outer - widget_metrics().popup_min_width).abs() < 2.0);
    assert!(find(&texts, "Insert Part").is_none());

    let texts = menu.hover(insert.center());
    let part = find(&texts, "Insert Part").expect("submenu opens on hover");
    assert!(part.left() > get("Ctrl+X").right());
    assert!((part.center().y - insert.center().y).abs() < 1.0);

    let texts = menu.hover(part.center());
    assert!(find(&texts, "Insert Part").is_some());
    let texts = menu.hover(cut.center());
    assert!(find(&texts, "Insert Part").is_none(), "sibling closes it");

    let texts = menu.hover(insert.center());
    let part = find(&texts, "Insert Part").expect("reopens");
    menu.button(part.center(), PointerButton::Primary);
    assert_eq!(menu.chosen.as_deref(), Some("part"));
    assert!(find(&menu.frame(vec![]), "Cut").is_none());
}

#[test]
fn disabled_rows_and_outside_clicks() {
    let mut menu = Menu {
        ctx: Context::default(),
        time: 0.0,
        chosen: None,
    };
    menu.frame(vec![]);
    menu.button(egui::pos2(40.0, 18.0), PointerButton::Secondary);
    let texts = menu.hover(egui::pos2(700.0, 500.0));
    let off = find(&texts, "Disabled").expect("disabled row drawn");
    menu.button(off.center(), PointerButton::Primary);
    assert_eq!(menu.chosen, None);
    assert!(find(&menu.frame(vec![]), "Cut").is_some());
    menu.button(egui::pos2(700.0, 500.0), PointerButton::Primary);
    assert!(find(&menu.frame(vec![]), "Cut").is_none());
}

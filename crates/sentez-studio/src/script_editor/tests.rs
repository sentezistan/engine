use super::*;
use egui::{Event, RawInput};

fn frame(ctx: &egui::Context, s: &mut EditorSession, id: InstanceId, events: Vec<Event>) {
    let input = RawInput {
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| show(ui, s, id));
    });
}

fn script(s: &mut EditorSession, source: &str) -> InstanceId {
    s.insert("Script");
    let id = s.primary().unwrap();
    s.set_property(id, "Source", Variant::String(source.into()));
    id
}

#[test]
fn regex_replace_all_expands_captures_and_undoes_once() {
    let mut s = EditorSession::new();
    let src = "print(item12)\nprint(item34)";
    let id = script(&mut s, src);
    let mut st = EditorState::new();
    st.buf.set_text(src);
    st.find.regex = true;
    st.find.query = "item(".into();
    st.find.with = "slot$1x".into();
    assert!(st.find.pattern().is_err());
    assert!(project_hits(&s, &st.find).is_empty());
    replace_matches(&mut s, id, &mut st);
    assert_eq!(source_of(&s, id), src);
    assert_eq!(st.buf.chars.iter().collect::<String>(), src);
    st.find.query = r"item(\d+)".into();
    replace_matches(&mut s, id, &mut st);
    assert_eq!(source_of(&s, id), "print(slot12x)\nprint(slot34x)");
    s.undo();
    assert_eq!(source_of(&s, id), src);
}

#[test]
fn all_scripts_link_opens_matching_line_and_keeps_search() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let first = script(&mut s, "print(0)");
    let target = script(&mut s, "-- ç\nprint(item42)");
    s.open_script(first);
    let find = FindState {
        query: r"item\d+".into(),
        open: true,
        project: true,
        regex: true,
        ..Default::default()
    };
    let mut pos = egui::Pos2::ZERO;
    for press in [None, Some(true), Some(false)] {
        let mut input = RawInput::default();
        if let Some(pressed) = press {
            input.events.push(Event::PointerMoved(pos));
            input.events.push(Event::PointerButton {
                pos,
                pressed,
                button: egui::PointerButton::Primary,
                modifiers: Default::default(),
            });
        }
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                pos = ui.next_widget_position() + egui::vec2(5., 6.);
                project_matches(ui, &mut s, &find);
            });
        });
    }
    assert!(s.open_scripts.contains(&target));
    assert_eq!(s.goto_line, Some((target, 2)));
    frame(&ctx, &mut s, target, vec![]);
    assert_eq!(s.documents.views[&target].caret, "-- ç\n".chars().count());
    let key = Id::new(("script_editor", target, s.documents.epoch));
    let state = ctx.data(|d| d.get_temp::<EditorState>(key)).unwrap();
    assert!(state.find.open && state.find.project && state.find.regex);
    assert_eq!(state.find.query, find.query);
}

#[test]
fn editor_draws_source_with_errors_and_folds() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "local x = 1\nfunction f()\n  print(y\nend\n");
    frame(&ctx, &mut s, id, vec![]);
    frame(&ctx, &mut s, id, vec![]);
}

#[test]
fn typing_reaches_the_instance_and_is_undoable() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "print(1)");
    s.goto_line = Some((id, 1));
    frame(&ctx, &mut s, id, vec![]);
    frame(&ctx, &mut s, id, vec![Event::Text("x".into())]);
    let src = source_of(&s, id);
    assert_eq!(src, "xprint(1)");
    s.undo();
    assert_ne!(source_of(&s, id), "xprint(1)");
}

#[test]
fn play_sees_the_last_keystroke_and_stop_restores_the_document() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "rint('last-edit')");
    s.open_script(id);
    s.goto_line = Some((id, 1));
    frame(&ctx, &mut s, id, vec![]);
    frame(&ctx, &mut s, id, vec![Event::Text("p".into())]);
    let selection = s.selection.clone();
    let tab = s.tab;
    let tool = s.tool;
    let point = s.insert_point;
    for count in 1..=2 {
        s.play();
        assert!(s.is_playing());
        s.tick(0.016);
        assert_eq!(
            s.log
                .lines()
                .iter()
                .filter(|l| l.text == "last-edit")
                .count(),
            count
        );
        s.tool = crate::session::Tool::Move;
        s.insert_point = sentez_types::glam::Vec3::ONE;
        s.documents.focus = None;
        s.stop();
        assert_eq!(s.documents.focus, Some(tab));
        assert_eq!(s.selection, selection);
        assert_eq!(s.tool, tool);
        assert_eq!(s.insert_point, point);
        assert!(s.dirty);
        assert_eq!(source_of(&s, id), "print('last-edit')");
    }
}

#[test]
fn external_changes_replace_the_buffer() {
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut s = EditorSession::new();
    let id = script(&mut s, "a");
    frame(&ctx, &mut s, id, vec![]);
    s.set_property(id, "Source", Variant::String("b = 2".into()));
    frame(&ctx, &mut s, id, vec![]);
    let st: EditorState = ctx
        .data_mut(|d| d.get_temp(Id::new(("script_editor", id, s.documents.epoch))))
        .unwrap();
    assert_eq!(st.buf.text(), "b = 2");
}

mod acceptance {
    use super::*;
    use egui::Key::*;
    fn key(key: egui::Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Default::default(),
        }
    }
    fn text(t: &str) -> Event {
        Event::Text(t.into())
    }
    struct Rig(egui::Context, EditorSession, InstanceId);
    impl Rig {
        fn new(initial: &str) -> Self {
            let ctx = egui::Context::default();
            crate::ui::install(&ctx);
            let mut s = EditorSession::new();
            let id = script(&mut s, initial);
            s.goto_line = Some((id, 1));
            frame(&ctx, &mut s, id, vec![]);
            Self(ctx, s, id)
        }
        fn send(&mut self, e: Vec<Event>) -> String {
            frame(&self.0, &mut self.1, self.2, e);
            source_of(&self.1, self.2)
        }
        fn state(&self) -> EditorState {
            self.0
                .data_mut(|d| {
                    d.get_temp(Id::new(("script_editor", self.2, self.1.documents.epoch)))
                })
                .unwrap()
        }
        fn typed(t: &str) -> Self {
            let mut r = Self::new("");
            r.send(vec![text(t)]);
            r
        }
        fn check(&mut self, want: &str) {
            assert_eq!(self.send(vec![key(Tab), text("\t")]), want);
            assert_eq!(self.send(vec![]), want);
            assert!(self.state().completion.is_none());
        }
    }
    #[test]
    fn global() {
        Rig::typed("local x = wor").check("local x = workspace");
    }
    #[test]
    fn method() {
        Rig::typed("game:GetS").check("game:GetService()");
    }
    #[test]
    fn service() {
        Rig::typed("game:GetService(\"Work").check("game:GetService(\"Workspace\")");
    }
    #[test]
    fn class() {
        Rig::typed("Instance.new(\"Pa").check("Instance.new(\"Pants\")");
    }
    #[test]
    fn middle() {
        let mut r = Rig::new("ace!");
        r.send(vec![text("worksp")]);
        r.check("workspace!");
        assert_eq!(r.state().buf.cursors[0].head, 9);
    }
    #[test]
    fn arrows() {
        let mut r = Rig::typed("game:Get");
        let items = r.state().completion.unwrap().completion.items;
        r.send(vec![key(ArrowDown), key(ArrowDown), key(ArrowUp)]);
        r.check(&format!("game:{}()", items[1].label));
    }
    #[test]
    fn filtering() {
        let mut r = Rig::typed("wo");
        r.send(vec![text("rksp")]);
        r.check("workspace");
    }
    #[test]
    fn immediate() {
        let mut r = Rig::typed("wor");
        assert_eq!(r.send(vec![key(Tab), text(" ")]), "workspace ");
        assert!(r.state().completion.is_none());
        assert_eq!(r.send(vec![text("=")]), "workspace =");
    }
    #[test]
    fn enter() {
        assert_eq!(
            Rig::typed("wor").send(vec![key(Enter), text("\n")]),
            "workspace"
        );
    }
    #[test]
    fn indent() {
        Rig::new("").check("\t");
    }
    #[test]
    fn multi() {
        let mut r = Rig::new("a\na");
        let mut st = r.state();
        st.buf.add_cursor(2);
        let id = Id::new(("script_editor", r.2, r.1.documents.epoch));
        r.0.data_mut(|d| d.insert_temp(id, st));
        r.send(vec![text("wor")]);
        r.check("wor\ta\nwor\ta");
    }
    #[test]
    fn comment() {
        Rig::typed("-- wor").check("-- wor\t");
    }
    #[test]
    fn string() {
        Rig::typed("\"wor").check("\"wor\t\"");
    }
    #[test]
    fn rapid() {
        let mut r = Rig::typed("wor");
        assert_eq!(r.send(vec![key(Tab), key(Tab)]), "workspace\t");
    }
    #[test]
    fn undo() {
        let mut r = Rig::typed("wor");
        r.check("workspace");
        r.1.undo();
        assert_eq!(r.send(vec![]), "wor");
    }
}

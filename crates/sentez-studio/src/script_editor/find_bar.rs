//! Find and replace bar.

use super::*;

pub(super) fn find_bar(ui: &mut Ui, s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    if !st.find.open {
        return;
    }
    let replace = config::ui_text().actions.replace.as_str();
    let c = &config::theme().colors;
    egui::Frame::none()
        .fill(rgb(c.panel_alt))
        .inner_margin(config::script_editor().find.margin)
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let r = ui.add(
                    TextEdit::singleline(&mut st.find.query)
                        .hint_text(config::ui_text().script_editor.find_hint.as_str())
                        .desired_width(config::script_editor().find.field_width),
                );
                if st.find.focus {
                    r.request_focus();
                    st.find.focus = false;
                }
                let labels = &config::script_editor().find;
                ui.toggle_value(&mut st.find.regex, labels.regex.as_str());
                ui.toggle_value(&mut st.find.project, labels.project.as_str());
                let found = st.find.matches(&st.buf.chars);
                ui.toggle_value(&mut st.find.case_sensitive, "Aa")
                    .on_hover_text(config::ui_text().script_editor.match_case.as_str());
                ui.toggle_value(
                    &mut st.find.whole_word,
                    config::ui_text().script_editor.whole_word_label.as_str(),
                )
                .on_hover_text(config::ui_text().script_editor.whole_word.as_str());
                if widgets::icon_button(
                    ui,
                    "chevron-up",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.previous_match.as_str(),
                )
                .clicked()
                {
                    find_step(st, false);
                }
                if widgets::icon_button(
                    ui,
                    "chevron-down",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.next_match.as_str(),
                )
                .clicked()
                {
                    find_step(st, true);
                }
                if r.has_focus() {
                    field_shortcuts(ui, st);
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let back = ui.input(|i| i.modifiers.shift);
                    find_step(st, !back);
                    r.request_focus();
                }
                ui.label(if found.is_empty() {
                    config::ui_text().script_editor.no_results.clone()
                } else {
                    config::ui_text()
                        .script_editor
                        .matches
                        .replace("{}", &found.len().to_string())
                });
                ui.toggle_value(&mut st.find.replace, replace).clicked();
                if widgets::icon_button(
                    ui,
                    "x",
                    config::script_editor().find.button_size,
                    config::ui_text().script_editor.close.as_str(),
                )
                .clicked()
                    || (r.has_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)))
                {
                    st.find.open = false;
                }
            });
            if !st.find.query.is_empty() {
                match st.find.pattern() {
                    Err(e) => {
                        ui.colored_label(
                            crate::ui::rgb(config::theme().colors.error),
                            e.to_string(),
                        );
                    }
                    Ok(_) if st.find.project => project_matches(ui, s, &st.find),
                    _ => {}
                }
            }
            if st.find.replace {
                ui.horizontal(|ui| {
                    let field = ui.add(
                        TextEdit::singleline(&mut st.find.with)
                            .hint_text(config::ui_text().script_editor.replace_hint.as_str())
                            .desired_width(config::script_editor().find.field_width),
                    );
                    if field.has_focus() {
                        field_shortcuts(ui, st);
                    }
                    if ui.button(replace).clicked() && replace_current(st) {
                        commit(
                            s,
                            id,
                            st,
                            config::ui_text().script_editor.replace_all.as_str(),
                        );
                    }
                    if ui
                        .button(config::ui_text().script_editor.replace_all.as_str())
                        .clicked()
                    {
                        replace_matches(s, id, st);
                    }
                });
            }
        });
}

pub(super) fn replace_matches(s: &mut EditorSession, id: InstanceId, st: &mut EditorState) {
    let Some(text) = st.find.replaced(&st.buf.chars) else {
        return;
    };
    st.buf.set_text(&text);
    commit(
        s,
        id,
        st,
        config::ui_text().script_editor.replace_all.as_str(),
    );
}

/// The code area's search keys while a field of the bar has the keyboard.
fn field_shortcuts(ui: &mut Ui, st: &mut EditorState) {
    use egui::{Key, Modifiers};
    let (previous, next, find, replace) = ui.input_mut(|i| {
        (
            i.consume_key(Modifiers::SHIFT, Key::F3),
            i.consume_key(Modifiers::NONE, Key::F3),
            i.consume_key(Modifiers::COMMAND, Key::F),
            i.consume_key(Modifiers::COMMAND, Key::H),
        )
    });
    if previous || next {
        find_step(st, !previous);
    }
    if find {
        st.find.focus = true;
    }
    if replace {
        st.find.replace = true;
    }
}

/// Selects the next or previous match from the caret, wrapping around.
pub(super) fn find_step(st: &mut EditorState, forward: bool) {
    let found = st.find.matches(&st.buf.chars);
    let head = st.buf.cursors[0].range();
    let from = if forward { head.1 } else { head.0 };
    if let Some(i) = find::next_from(&found, from, forward) {
        st.find.current = i;
        st.buf.cursors = vec![Cursor {
            anchor: found[i].0,
            head: found[i].1,
        }];
        st.reveal = true;
    }
}

/// Replaces the selected match and moves to the next one; with no match selected it only moves.
pub(super) fn replace_current(st: &mut EditorState) -> bool {
    let selected = st.buf.cursors[0].range();
    let hit = st.find.matches(&st.buf.chars).contains(&selected);
    if hit {
        let Some(with) = st.find.expanded(&st.buf.chars, selected) else {
            return false;
        };
        st.buf.replace_range(selected.0, selected.1, &with);
    }
    find_step(st, true);
    hit
}

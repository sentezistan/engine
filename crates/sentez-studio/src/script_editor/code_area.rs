//! The text surface: input, painting and completion.

use super::*;

pub(super) fn code_area(
    ui: &mut Ui,
    s: &mut EditorSession,
    id: InstanceId,
    st: &mut EditorState,
    key: Id,
) {
    let t = config::theme();
    let syn = &config::syntax().colors;
    let font = FontId::monospace(t.metrics.code_font_size);
    let line_h = ui.fonts(|f| f.row_height(&font)) + config::script_editor().layout.line_extra;
    let char_w = ui.fonts(|f| f.glyph_width(&font, '0'));
    let focused = ui.memory(|m| m.has_focus(key));
    let page = ((ui.available_height() / line_h) as usize).max(1);

    sync_source(s, id, st);
    let mut reveal_input = false;
    if focused {
        for event in ui.input(|i| i.events.clone()) {
            if st.completion.is_none() && st.snippet_key(&event) {
                reveal_input = true;
                continue;
            }
            let mut out = input::handle(ui, &mut st.buf, st.completion.is_some(), page, event);
            if out.undo || out.redo {
                if out.undo {
                    s.undo();
                } else {
                    s.redo();
                }
                follow_history(s, id, st);
                out.moved = true;
            }
            if let Some(forward) = out.find_step {
                find_step(st, forward);
            }
            if let Some(replace) = out.open_find.take() {
                st.find.open = true;
                st.find.replace = replace;
                st.find.focus = true;
                let (a, b) = st.buf.cursors[0].range();
                if a != b && st.buf.line_of(a) == st.buf.line_of(b) {
                    st.find.query = st.buf.chars[a..b].iter().collect();
                }
            }
            if let Some(fold_it) = out.fold {
                let line = st.buf.line_of(st.buf.cursors[0].head);
                let target = st
                    .analysis
                    .folds
                    .iter()
                    .filter(|f| f.start_line <= line && line <= f.end_line)
                    .max_by_key(|f| f.start_line)
                    .map(|f| f.start_line);
                if let Some(l) = target {
                    if fold_it {
                        st.folded.insert(l);
                    } else {
                        st.folded.remove(&l);
                    }
                }
            }
            let db = sentez_reflection::embedded();
            match out.completion_key.take() {
                Some(CompletionKey::Close) => st.completion = None,
                Some(k) => {
                    if let Some(c) = st.completion.as_mut() {
                        let n = c.completion.items.len().max(1);
                        match k {
                            CompletionKey::Up => c.selected = (c.selected + n - 1) % n,
                            CompletionKey::Down => c.selected = (c.selected + 1) % n,
                            _ => {}
                        }
                    }
                    if k == CompletionKey::Accept {
                        if let Some(c) = st.completion.take() {
                            accept(s, id, st, &c, c.selected);
                            out.edited = true;
                        }
                    }
                }
                None => {}
            }
            if out.edited {
                sync_source(s, id, st);
            }
            if out.edited || out.moved || out.forced_completion {
                let caret = st.buf.cursors.last().map_or(0, |c| c.head);
                let previous = st
                    .completion
                    .as_ref()
                    .filter(|c| c.selected != 0)
                    .and_then(|c| c.completion.items.get(c.selected));
                let want = out.forced_completion
                    || out.typed_trigger
                    || (st.completion.is_some() && out.edited);
                st.completion = if want && st.buf.cursors.len() == 1 {
                    completion::complete(&st.analysis, caret, &db, out.forced_completion).map(|c| {
                        CompletionState {
                            selected: previous
                                .and_then(|p| c.items.iter().position(|i| i.label == p.label))
                                .unwrap_or_default(),
                            completion: c,
                        }
                    })
                } else {
                    None
                };
            }

            reveal_input |= out.edited || out.moved;
        }
    }
    let db = sentez_reflection::embedded();
    let caret = st
        .buf
        .cursors
        .last()
        .map_or(0, |c| c.head)
        .min(st.buf.chars.len());
    if reveal_input {
        st.reveal = true;
        let line = st.buf.line_of(caret);
        let hidden: Vec<usize> = st
            .analysis
            .folds
            .iter()
            .filter(|f| f.start_line < line && line <= f.end_line)
            .map(|f| f.start_line)
            .collect();
        for h in hidden {
            st.folded.remove(&h);
        }
    }
    let total = st.buf.line_count();
    let starts = view::line_starts(&st.buf.chars);
    let visible = view::visible_lines(&st.analysis, &st.folded, total);
    let digits = total.to_string().len().max(2);
    let m = Metrics {
        font: font.clone(),
        line_h,
        char_w,
        gutter_w: digits as f32 * char_w + config::script_editor().layout.gutter_pad,
    };
    let max_len = starts
        .iter()
        .enumerate()
        .map(|(i, s)| starts.get(i + 1).map_or(st.buf.chars.len(), |n| n - 1) - s)
        .max()
        .unwrap_or(0);
    let found = if st.find.open {
        st.find.matches(&st.buf.chars)
    } else {
        Vec::new()
    };
    let avail = ui.available_rect_before_wrap();
    let content_w =
        (m.gutter_w + max_len as f32 * char_w + config::script_editor().layout.content_width_pad)
            .max(avail.width());
    let content_h =
        visible.len() as f32 * line_h + config::script_editor().layout.content_height_pad;
    let time = ui.input(|i| i.time);
    let mut caret_screen: Option<Pos2> = None;
    let mut picked: Option<usize> = None;
    let mut hover: Option<String> = None;
    let mut reveal = std::mem::take(&mut st.reveal);
    let mut acts: Vec<Act> = Vec::new();

    let offset = s.documents.views.entry(id).or_default().scroll;
    let scroll = egui::ScrollArea::both()
        .id_salt(key.with("scroll"))
        .scroll_offset(offset.into())
        .auto_shrink([false, false])
        .show_viewport(ui, |ui, viewport| {
            let (rect, _) = ui.allocate_exact_size(
                vec2(content_w, content_h.max(viewport.height())),
                Sense::hover(),
            );
            let resp = ui.interact(rect, key, Sense::click_and_drag());
            if !s.is_playing() {
                resp.context_menu(|ui| {
                    let t = &config::ui_text().assistant;
                    if ui.button(&t.fix_script).clicked() {
                        crate::panels::ask(ui.ctx(), s, Some(id), &t.analyze_script);
                        ui.close_menu();
                    }
                });
            }
            ui.memory_mut(|mem| {
                mem.set_focus_lock_filter(
                    key,
                    EventFilter {
                        horizontal_arrows: true,
                        vertical_arrows: true,
                        tab: true,
                        escape: false,
                    },
                )
            });
            let frame = view::Frame {
                a: &st.analysis,
                buf: &st.buf,
                m: &m,
                origin: rect.min,
                visible: &visible,
                starts: &starts,
                folded: &st.folded,
                found: &found,
                focused,
                time,
            };
            let first_row = (viewport.min.y / line_h).floor().max(0.0) as usize;
            let last_row = ((viewport.max.y / line_h).ceil() as usize + 1).min(visible.len());
            let painter = ui.painter_at(ui.clip_rect());
            painter.rect_filled(ui.clip_rect(), 0.0, rgb(config::theme().colors.panel_dark));
            frame.paint(ui, &painter, first_row..last_row, content_w);
            caret_screen = frame.pos_of(ui, caret);
            if reveal {
                if let Some(p) = caret_screen {
                    ui.scroll_to_rect(
                        Rect::from_min_size(p, vec2(char_w, line_h))
                            .expand2(vec2(config::script_editor().layout.scroll_margin_x, line_h)),
                        None,
                    );
                }
                reveal = false;
            }
            let index_at = |ui: &Ui, pos: Pos2| -> Option<(usize, bool)> {
                let row = ((pos.y - rect.min.y) / line_h).floor();
                if row < 0.0 {
                    return None;
                }
                let line = *visible.get((row as usize).min(visible.len() - 1))?;
                let (ls, le) = (starts[line], frame.line_end(line));
                let x = pos.x - rect.min.x - m.gutter_w;
                let g = view::layout(ui, &st.analysis, ls, le, &font);
                let idx = ls + g.cursor_from_pos(vec2(x, 0.0)).ccursor.index.min(le - ls);
                Some((idx, x <= g.size().x + char_w))
            };
            let mods = ui.input(|i| i.modifiers);
            if let Some(pos) = resp.interact_pointer_pos() {
                let gutter = pos.x < rect.min.x + m.gutter_w;
                let line_hit = index_at(ui, pos);
                if resp.drag_started() || resp.clicked() {
                    resp.request_focus();
                    if gutter
                        && pos.x
                            > rect.min.x + m.gutter_w
                                - config::script_editor().layout.gutter_hit_inset
                    {
                        if let Some((idx, _)) = line_hit {
                            acts.push(Act::Fold(idx));
                        }
                    } else if let Some((idx, _)) = line_hit {
                        acts.push(if mods.alt {
                            Act::Add(idx)
                        } else if mods.shift {
                            Act::Extend(idx)
                        } else {
                            Act::Set(idx)
                        });
                    }
                } else if resp.dragged() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Extend(idx));
                    }
                }
                if resp.double_clicked() && !gutter {
                    if let Some((idx, _)) = line_hit {
                        acts.push(Act::Word(idx));
                    }
                }
            }
            if resp.hovered() && !resp.dragged() {
                if let Some(pos) = resp.hover_pos() {
                    if let Some((idx, inside)) = index_at(ui, pos) {
                        if inside {
                            hover = hover::hover_text(&st.analysis, idx, &db);
                        }
                    }
                }
            }
            if let Some(text) = hover.take() {
                resp.on_hover_text(text);
            }
        });

    s.documents.views.entry(id).or_default().scroll = scroll.state.offset.into();
    apply_mouse(st, acts);
    scroll_markers(ui, st, avail, total, &found, syn);
    if focused {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(
                config::script_editor().layout.caret_repaint_ms,
            ));
        if let Some(p) = caret_screen {
            if let Some(c) = st.completion.as_mut() {
                picked = popup::show_completion(ui.ctx(), p + vec2(0.0, line_h), c, &font)
                    .and_then(|it| c.completion.items.iter().position(|x| x.label == it.label));
            } else if let Some(sig) = signature::signature_at(&st.analysis, caret, &db) {
                popup::show_signature(ui.ctx(), p - vec2(0.0, 2.0), &sig, &font);
            }
        }
    }
    if let Some((i, c)) = picked.and_then(|i| st.completion.take().map(|c| (i, c))) {
        accept(s, id, st, &c, i);
    }
}

pub(super) enum Act {
    Fold(usize),
    Add(usize),
    Extend(usize),
    Set(usize),
    Word(usize),
}

pub(super) fn apply_mouse(st: &mut EditorState, acts: Vec<Act>) {
    for act in acts {
        st.completion = None;
        match act {
            Act::Fold(idx) => {
                let line = st.buf.line_of(idx);
                if st.analysis.folds.iter().any(|f| f.start_line == line)
                    && !st.folded.remove(&line)
                {
                    st.folded.insert(line);
                }
            }
            Act::Add(idx) => st.buf.add_cursor(idx),
            Act::Extend(idx) => {
                let last = st.buf.cursors.len() - 1;
                st.buf.cursors[last].head = idx;
            }
            Act::Set(idx) => {
                st.buf.cursors = vec![Cursor::at(idx)];
                st.completion = None;
            }
            Act::Word(idx) => {
                let (a, b) = st.buf.word_range(idx);
                st.buf.cursors = vec![Cursor { anchor: a, head: b }];
            }
        }
    }
}

pub(super) fn accept(
    s: &mut EditorSession,
    id: InstanceId,
    st: &mut EditorState,
    c: &CompletionState,
    index: usize,
) {
    let Some(item) = c.completion.items.get(index) else {
        return;
    };
    let caret = st.buf.cursors[0].head;
    let end = caret
        + st.buf.chars[caret..]
            .iter()
            .take_while(|ch| ch.is_alphanumeric() || **ch == '_')
            .count();
    if item.kind == completion::ItemKind::Snippet {
        if let Some(template) = config::script_editor().snippets.get(&item.label) {
            let start = c.completion.start;
            let indent: String = st.buf.chars[..start]
                .rsplit(|ch| *ch == '\n')
                .next()
                .unwrap_or_default()
                .iter()
                .take_while(|ch| ch.is_whitespace())
                .collect();
            let (body, stops) = snippet::expand(&template.replace('\n', &format!("\n{indent}")));
            let caret = stops.first().copied().unwrap_or(body.chars().count());
            st.buf.replace_range(start, end, &body);
            st.buf.cursors = vec![Cursor::at(start + caret)];
            let rest = stops.get(1..).unwrap_or_default();
            st.stops = snippet::Stops::new(start, st.buf.chars.len(), rest);
        }
    } else {
        st.buf.replace_range(c.completion.start, end, &item.label);
    }
    let callable = matches!(
        item.kind,
        completion::ItemKind::Function | completion::ItemKind::Method
    );
    let next = st.buf.chars.get(st.buf.cursors[0].head).copied();
    if callable
        && config::script_editor().editing.auto_parentheses
        && !matches!(next, Some('(' | '"' | '\'' | '{'))
    {
        let at = st.buf.cursors[0].head;
        st.buf.replace_range(at, at, "()");
        if !item.detail.contains("()") {
            st.buf.cursors = vec![Cursor::at(at + 1)];
        }
    }
    commit(
        s,
        id,
        st,
        config::ui_text().script_editor.accept_completion.as_str(),
    );
}

pub(super) fn scroll_markers(
    ui: &Ui,
    st: &EditorState,
    avail: Rect,
    total: usize,
    found: &[(usize, usize)],
    syn: &config::SyntaxColors,
) {
    let painter = ui.painter();
    let mark = |line: usize, color: egui::Color32, x: f32| {
        let y = avail.min.y
            + (line as f32 + config::script_editor().marks.center) / total.max(1) as f32
                * avail.height();
        painter.rect_filled(
            Rect::from_center_size(
                pos2(avail.max.x - x, y),
                vec2(
                    config::script_editor().marks.size[0],
                    config::script_editor().marks.size[1],
                ),
            ),
            0.0,
            color,
        );
    };
    for (a, _) in found {
        mark(
            st.buf.line_of(*a),
            rgb(config::script_editor().marks.match_color),
            config::script_editor().marks.match_x,
        );
    }
    for c in &st.buf.cursors {
        mark(
            st.buf.line_of(c.head),
            egui::Color32::from_gray(config::script_editor().marks.cursor_gray),
            config::script_editor().marks.cursor_x,
        );
    }
    for d in &st.analysis.diagnostics {
        mark(
            d.line,
            rgb(if d.severity == Severity::Error {
                syn.error
            } else {
                syn.warning
            }),
            config::script_editor().marks.diagnostic_x,
        );
    }
}

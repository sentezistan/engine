//! Search across every script in the place.

use super::*;

pub(super) fn project_hits(
    s: &EditorSession,
    re: &regex::Regex,
) -> Vec<(InstanceId, usize, String)> {
    let dm = s.dm.borrow();
    let mut hits = Vec::new();
    for id in dm.descendants(dm.root()) {
        if !dm.is_a(id, sentez_types::names::LuaSourceContainer) {
            continue;
        }
        let text = source_of(s, id);
        let mut last = 0;
        let mut line = 1;
        for m in re.find_iter(&text) {
            line += text[last..m.start()].matches('\n').count();
            last = m.start();
            if hits.last().is_some_and(|(i, l, _)| *i == id && *l == line) {
                continue;
            }
            hits.push((id, line, dm.full_name(id)));
        }
    }
    hits
}

pub(super) fn project_matches(ui: &mut Ui, s: &mut EditorSession, re: &regex::Regex) {
    let hits = project_hits(s, re);
    egui::ScrollArea::vertical()
        .max_height(config::script_editor().find.results_height)
        .show_rows(ui, ui.spacing().interact_size.y, hits.len(), |ui, rows| {
            for i in rows {
                let (id, line, name) = &hits[i];
                if ui.link(format!("{name}:{line}")).clicked() {
                    s.open_script(*id);
                    s.goto_line = Some((*id, *line));
                }
            }
        });
}

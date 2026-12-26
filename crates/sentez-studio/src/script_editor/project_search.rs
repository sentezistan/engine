//! Search across every script in the place.

use super::*;

/// Uses the same matcher as the in-file search, so both agree on case and whole words.
pub(super) fn project_hits(
    s: &EditorSession,
    find: &FindState,
) -> Vec<(InstanceId, usize, String)> {
    let dm = s.dm.borrow();
    let mut hits: Vec<(InstanceId, usize, String)> = Vec::new();
    for id in dm.descendants(dm.root()) {
        if !dm.is_a(id, sentez_types::names::LuaSourceContainer) {
            continue;
        }
        let chars: Vec<char> = source_of(s, id).chars().collect();
        let mut last = 0;
        let mut line = 1;
        for (start, _) in find.matches(&chars) {
            line += chars[last..start].iter().filter(|c| **c == '\n').count();
            last = start;
            if hits.last().is_some_and(|(i, l, _)| *i == id && *l == line) {
                continue;
            }
            hits.push((id, line, dm.full_name(id)));
        }
    }
    hits
}

/// Where a clicked result leaves the search for the tab it opens.
pub(super) fn carried_find(id: InstanceId) -> Id {
    Id::new(("script_find_carry", id))
}

pub(super) fn project_matches(ui: &mut Ui, s: &mut EditorSession, find: &FindState) {
    let hits = project_hits(s, find);
    egui::ScrollArea::vertical()
        .max_height(config::script_editor().find.results_height)
        .show_rows(ui, ui.spacing().interact_size.y, hits.len(), |ui, rows| {
            for i in rows {
                let (id, line, name) = &hits[i];
                if ui.link(format!("{name}:{line}")).clicked() {
                    let mut carried = find.clone();
                    carried.focus = false;
                    ui.data_mut(|d| d.insert_temp(carried_find(*id), carried));
                    s.open_script(*id);
                    s.goto_line = Some((*id, *line));
                }
            }
        });
}

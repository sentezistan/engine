use crate::config::project_settings::Packages;
use crate::session::EditorSession;
use sentez_project::packages::{self, Inventory, Manifest};
use std::io::Read;
use std::path::PathBuf;

#[derive(Clone, Default)]
struct State {
    selected: Vec<Manifest>,
    remove: Option<String>,
    inventory: Option<(u64, Inventory)>,
    message: String,
}

fn read(paths: Vec<PathBuf>, mut remaining: u64) -> Result<Vec<Manifest>, String> {
    let mut batch = Vec::new();
    for path in paths {
        let file = std::fs::File::open(&path).map_err(|e| e.to_string())?;
        let mut source = String::new();
        file.take(remaining.saturating_add(1))
            .read_to_string(&mut source)
            .map_err(|e| e.to_string())?;
        remaining = remaining.checked_sub(source.len() as u64)
            .ok_or_else(|| sentez_types::text::get("package.size").to_owned())?;
        let manifest = Manifest::parse(&source).map_err(|e| format!("{} — {e}", path.display()))?;
        for (name, code) in &manifest.modules {
            if let Some(issue) = sentez_luau::check_syntax(code) {
                return Err(format!("{} / {name} ({}) — {}", manifest.name, issue.line, issue.message));
            }
        }
        batch.push(manifest);
    }
    Ok(batch)
}

fn commit(session: &mut EditorSession, labels: &Packages, state: &State) -> Result<(), String> {
    if let Some((_, inventory)) = &state.inventory {
        let dm = session.dm.borrow();
        for (name, package) in inventory {
            let affected = state.remove.as_ref() == Some(name)
                || state.selected.iter().any(|m| &m.name == name);
            if affected && session.open_scripts.iter().any(|&id| dm.is_descendant_of(id, package.id)) {
                return Err(labels.close.clone());
            }
        }
    }
    if let Some(name) = &state.remove {
        session.try_edit(&labels.remove, |dm| packages::remove(dm, name))?;
    } else {
        session.try_edit(&labels.install, |dm| packages::install(dm, &state.selected))?;
    }
    session.prune();
    Ok(())
}

pub(super) fn show(ui: &mut egui::Ui, session: &mut EditorSession, labels: &Packages) {
    let id = ui.id().with((&labels.title, session.documents.epoch));
    let mut state = ui.data_mut(|d| d.remove_temp::<State>(id)).unwrap_or_default();
    let revision = session.dm.borrow().revision();
    if state.inventory.as_ref().is_none_or(|(r, _)| *r != revision) {
        state.inventory = match packages::inventory(&session.dm.borrow()) {
            Ok(entries) => Some((revision, entries)),
            Err(error) => {
                ui.label(error);
                return;
            }
        };
        state.remove = None;
    }
    if ui.button(&labels.choose).clicked() {
        if let Some(paths) = rfd::FileDialog::new()
            .add_filter(labels.title.as_str(), &[labels.extension.as_str()])
            .pick_files()
        {
            state.selected.clear();
            state.remove = None;
            state.message.clear();
            match read(paths, labels.limit_bytes) {
                Ok(batch) => state.selected = batch,
                Err(error) => state.message = error,
            }
        }
    }
    let entries = &state.inventory.as_ref().expect("inventory loaded").1;
    if entries.is_empty() {
        ui.weak(&labels.empty);
    }
    for (name, package) in entries {
        ui.horizontal_wrapped(|ui| {
            if ui.link(format!("{name} {}", package.version)).clicked() {
                session.select(package.id, false);
            }
            if ui.small_button(&labels.remove).clicked() {
                state.selected.clear();
                state.remove = Some(name.clone());
                state.message.clear();
            }
        });
        for (dep, range) in &package.dependencies {
            ui.weak(labels.requirement(dep, range));
        }
    }
    if !state.selected.is_empty() || state.remove.is_some() {
        ui.separator();
        let action = if let Some(name) = &state.remove {
            ui.strong(name);
            &labels.confirm
        } else {
            ui.label(&labels.review);
            for m in &state.selected {
                ui.strong(format!("{} {}", m.name, m.version));
                for (dep, range) in &m.dependencies {
                    ui.weak(labels.requirement(dep, range));
                }
                for (name, code) in &m.modules {
                    ui.push_id((&m.name, name), |ui| {
                        ui.collapsing(name, |ui| { ui.monospace(code); });
                    });
                }
            }
            &labels.install
        };
        if ui.button(action).clicked() {
            match commit(session, labels, &state) {
                Ok(()) => {
                    state.selected.clear();
                    state.remove = None;
                    state.message = labels.done.clone();
                }
                Err(error) => state.message = error,
            }
        }
        if ui.button(&labels.cancel).clicked() {
            state.selected.clear();
            state.remove = None;
            state.message.clear();
        }
    }
    if !state.message.is_empty() {
        ui.label(&state.message);
    }
    ui.data_mut(|d| d.insert_temp(id, state));
}

#[cfg(test)]
mod tests;

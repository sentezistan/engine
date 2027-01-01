use crate::session::prefab::{linked_root, Command};
use crate::session::EditorSession;
use sentez_types::{names as n, InstanceId};

pub(super) fn show(ui: &mut egui::Ui, s: &mut EditorSession, id: InstanceId, filter: &str) {
    if s.is_playing() || !n::Prefab.to_lowercase().contains(filter) {
        return;
    }
    let labels = &crate::config::ui_text().prefab;
    let dm = s.dm.borrow();
    let Some(class) = dm.class(id) else { return };
    if dm.db().is_service(class) || id == dm.root() || class == n::Scene {
        return;
    }
    let source = sentez_dom::prefab::source(&dm, id);
    let mut command = None;
    let mut select = None;
    ui.horizontal_wrapped(|ui| {
        if class == n::Prefab {
            if ui.button(&labels.instantiate).clicked() {
                command = Some(Command::Instantiate);
            }
        } else if let Some(target) = source {
            if dm.is_in_game(target) {
                if ui.button(&labels.source).clicked() {
                    select = Some(target);
                }
                if ui.button(&labels.apply).clicked() {
                    command = Some(Command::Apply);
                }
                if ui.button(&labels.revert).clicked() {
                    command = Some(Command::Revert);
                }
            }
            if ui.button(&labels.unpack).clicked() {
                command = Some(Command::Unpack);
            }
        } else if dm.find_first_ancestor_which_is_a(id, n::Prefab).is_none()
            && dm.parent(id).and_then(|p| linked_root(&dm, p)).is_none()
            && ui.button(&labels.create).clicked()
        {
            command = Some(Command::Create);
        }
    });
    drop(dm);
    if let Some(target) = select {
        s.select(target, false);
    } else if let Some(command) = command {
        s.prefab_command(id, command);
    }
}

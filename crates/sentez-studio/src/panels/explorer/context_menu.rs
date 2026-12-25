use super::actions::TreeAction;
use crate::session::EditorSession;
use crate::ui::widgets::context_menu_entry;
use egui::Ui;
use sentez_types::InstanceId;

/// Right-click menu of an Explorer row (the row is already part of the selection).
pub fn show(ui: &mut Ui, s: &EditorSession, id: InstanceId, out: &mut Vec<TreeAction>) {
    let (is_service, groupable) = {
        let dm = s.dm.borrow();
        let class = dm.class(id).unwrap_or("");
        (
            dm.db().is_service(class),
            dm.is_a(id, sentez_types::names::Model) || dm.is_a(id, sentez_types::names::Folder),
        )
    };
    let entry = context_menu_entry;
    if [false, true]
        .into_iter()
        .any(|ch| sentez_dom::starters::container(&s.dm.borrow(), ch) == Some(id))
        && entry(
            ui,
            &sentez_dom::starters::CONFIG.insert,
            "",
            !s.is_playing(),
        )
    {
        out.push(TreeAction::Defaults(id));
    }
    if [false, true]
        .into_iter()
        .any(|ch| sentez_dom::starters::container(&s.dm.borrow(), ch) == Some(id))
        && entry(
            ui,
            &sentez_dom::starters::CONFIG.restore,
            "",
            !s.is_playing(),
        )
    {
        out.push(TreeAction::RestoreDefaults(id));
    }
    let m = &crate::config::theme().metrics;
    if s.dm.borrow().is_a(id, &m.document_class) && entry(ui, &m.open_document, "", true) {
        out.push(TreeAction::OpenScript(id));
    }
    ui.set_min_width(m.menu_min_width);
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.cut"),
        "Ctrl+X",
        !is_service,
    ) {
        out.push(TreeAction::Cut);
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.copy"),
        "Ctrl+C",
        !is_service,
    ) {
        out.push(TreeAction::Copy);
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.paste_into"),
        "Ctrl+Shift+V",
        !s.clipboard.is_empty(),
    ) {
        out.push(TreeAction::Paste { into: true });
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.duplicate"),
        "Ctrl+D",
        !is_service,
    ) {
        out.push(TreeAction::Duplicate);
    }
    if entry(
        ui,
        "Delete",
        sentez_types::text::get("studio_context_menu.del"),
        !is_service,
    ) {
        out.push(TreeAction::Delete);
    }
    ui.separator();
    if entry(ui, "Group", "Ctrl+G", !is_service) {
        out.push(TreeAction::Group(sentez_types::names::Model));
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.group_as_folder"),
        "Ctrl+Alt+G",
        !is_service,
    ) {
        out.push(TreeAction::Group(sentez_types::names::Folder));
    }
    if entry(ui, "Ungroup", "Ctrl+U", groupable) {
        out.push(TreeAction::Ungroup);
    }
    ui.separator();
    let pos = ui.min_rect().left_top();
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.insert_object"),
        "",
        true,
    ) {
        out.push(TreeAction::InsertPopup(id, pos));
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.rename"),
        sentez_types::names::F2,
        !is_service,
    ) {
        out.push(TreeAction::StartRename(id));
    }
    if entry(
        ui,
        sentez_types::text::get("studio_context_menu.save_as"),
        "",
        !is_service,
    ) {
        out.push(TreeAction::SaveAs);
    }
}

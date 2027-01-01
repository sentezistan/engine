use crate::config::project_settings::Actions;
use crate::session::EditorSession;
use sentez_dom::input_actions::{ActionMap, DEVICES};

#[derive(Clone, Default)]
struct Draft {
    context: String,
    action: String,
    button: String,
}

pub(super) fn show(ui: &mut egui::Ui, session: &mut EditorSession, labels: &Actions) {
    let id = ui.id().with(session.documents.epoch);
    let revision = session.dm.borrow().revision();
    let cached = ui.data_mut(|d| d.remove_temp::<(u64, ActionMap)>(id));
    let mut map = match cached {
        Some((version, map)) if version == revision => map,
        _ => match ActionMap::read(&session.dm.borrow()) {
            Ok(map) => map,
            Err(error) => {
                ui.label(error);
                return;
            }
        },
    };
    let mut draft = ui.data_mut(|d| d.remove_temp::<Draft>(id)).unwrap_or_default();
    let mut changed = false;
    ui.weak(&labels.description);
    if map.contexts.is_empty() {
        ui.weak(&labels.empty);
    } else {
        let selected = if map.initial.is_empty() {
            &labels.disabled
        } else {
            &map.initial
        };
        egui::ComboBox::from_label(&labels.initial)
            .selected_text(selected)
            .show_ui(ui, |ui| {
                changed |= ui.selectable_value(&mut map.initial, String::new(), &labels.disabled).changed();
                for name in map.contexts.keys() {
                    changed |= ui.selectable_value(&mut map.initial, name.clone(), name).changed();
                }
            });
    }
    let mut remove = None;
    egui::Grid::new(id.with(&labels.title)).striped(true).show(ui, |ui| {
        ui.strong(&labels.context);
        ui.strong(&labels.action);
        ui.strong(&labels.button);
        ui.end_row();
        for (context, bindings) in &map.contexts {
            for (input, action) in bindings {
                if ui.link(context).clicked() {
                    draft.context.clone_from(context);
                }
                if ui.link(action).clicked() {
                    draft.context.clone_from(context);
                    draft.action.clone_from(action);
                    draft.button.clone_from(input);
                }
                ui.label(input);
                if ui.button(&labels.remove).clicked() {
                    remove = Some((context.clone(), input.clone()));
                }
                ui.end_row();
            }
        }
    });
    if let Some((context, button)) = remove {
        if let Some(bindings) = map.contexts.get_mut(&context) {
            bindings.remove(&button);
            if bindings.is_empty() {
                map.contexts.remove(&context);
                if map.initial == context {
                    map.initial.clear();
                }
            }
            changed = true;
        }
    }
    ui.separator();
    egui::Grid::new(id.with(&labels.add)).show(ui, |ui| {
        ui.label(&labels.context);
        ui.text_edit_singleline(&mut draft.context);
        ui.end_row();
        ui.label(&labels.action);
        ui.text_edit_singleline(&mut draft.action);
        ui.end_row();
        ui.label(&labels.button);
        egui::ComboBox::from_id_salt(id.with(&labels.button))
            .selected_text(&draft.button)
            .show_ui(ui, |ui| {
                for name in DEVICES.inputs() {
                    ui.selectable_value(&mut draft.button, name.clone(), name);
                }
            });
        ui.end_row();
    });
    let context = draft.context.trim();
    let action = draft.action.trim();
    let old = map.action(context, &draft.button);
    let caption = if old.is_some() { &labels.replace } else { &labels.add };
    let ready = !context.is_empty() && !action.is_empty() && !draft.button.is_empty()
        && old != Some(action);
    if ui.add_enabled(ready, egui::Button::new(caption)).clicked() {
        match map.bind(context, &draft.button, action) {
            Ok(()) => changed = true,
            Err(error) => session.error(error),
        }
    }
    if changed {
        if let Err(error) = session.try_edit(&labels.history, |dm| map.write(dm)) {
            session.error(error);
        }
    } else {
        ui.data_mut(|d| d.insert_temp(id, (revision, map)));
    }
    ui.data_mut(|d| d.insert_temp(id, draft));
}

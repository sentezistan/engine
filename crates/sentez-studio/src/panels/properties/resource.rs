//! Typed resource fields use the regular property cells, with a separate edit namespace.
use super::{components, Edit, Row};
use crate::config;
use crate::session::EditorSession;
use egui::Ui;
use sentez_dom::{attributes::valid_attribute_name, DataModel, DomError};
use sentez_reflection::{ValueCategory, ValueType};
use sentez_types::{names as n, InstanceId, Variant};

#[cfg(test)]
mod tests;

pub(super) const PREFIX: char = '@';

pub(super) fn append_rows(dm: &DataModel, id: InstanceId, rows: &mut Vec<Row>) {
    let Some(schema) = dm.resource_schema(id).and_then(|key| dm.instance(key)) else {
        return;
    };
    for field in schema.attributes.keys() {
        let Ok(value) = dm.resource_field(id, field) else {
            continue;
        };
        let category = match value {
            Variant::Vector2(_) | Variant::Vector3(_) | Variant::Color3(_) => ValueCategory::DataType,
            _ => ValueCategory::Primitive,
        };
        rows.push(Row {
            name: format!("{PREFIX}{field}"),
            category: config::ui_text().resource.fields.clone(),
            ty: ValueType {
                category,
                name: value.type_name().into(),
            },
            read_only: false,
            values: vec![value.clone()],
        });
    }
}

pub(super) fn apply(s: &mut EditorSession, ids: &[InstanceId], field: &str, edit: Edit, key: String) {
    let labels = &config::ui_text().resource;
    let label = sentez_types::text::fill("studio_properties.set", &[&field]);
    let result = s.edit(&label, Some(key), |dm| -> Result<(), DomError> {
        let mut pending = Vec::with_capacity(ids.len());
        for &id in ids {
            let current = dm.resource_field(id, field)?;
            let value = match &edit {
                Edit::Whole(v) => Some(v.clone()),
                Edit::Component(index, x) => components::set(current, *index, *x),
                Edit::Reset if dm.is_a(id, n::ResourceSchema) => labels
                    .defaults
                    .iter()
                    .find(|v| v.type_name() == current.type_name())
                    .cloned(),
                Edit::Reset => None,
            };
            if value.is_none() && !matches!(edit, Edit::Reset) {
                return Err(DomError::UnknownMember(field.into(), dm.name(id).into()));
            }
            pending.push((id, value));
        }
        dm.set_resource_fields(field, pending)
    });
    if let Err(e) = result {
        s.error(e.to_string());
    }
}

#[derive(Default)]
pub(super) struct Editor {
    name: String,
    kind: usize,
}

impl Editor {
    pub(super) fn show(&mut self, ui: &mut Ui, s: &mut EditorSession, id: InstanceId) {
        let labels = &config::ui_text().resource;
        {
            let dm = s.dm.borrow();
            if dm.is_a(id, n::CustomResource) && dm.resource_schema(id).is_none() {
                ui.label(&labels.missing);
            }
            if !dm.is_a(id, n::ResourceSchema) {
                return;
            }
        }
        ui.add(egui::TextEdit::singleline(&mut self.name).hint_text(&labels.name));
        let name = self.name.trim();
        let exists = s.dm.borrow().attribute(id, name).is_some();
        let valid = valid_attribute_name(name) && !exists;
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt(id)
                .selected_text(labels.defaults[self.kind].type_name())
                .show_ui(ui, |ui| {
                    for (i, v) in labels.defaults.iter().enumerate() {
                        ui.selectable_value(&mut self.kind, i, v.type_name());
                    }
                });
            if ui.add_enabled(valid, egui::Button::new(&labels.add)).clicked() {
                action = Some((&labels.add, Some(labels.defaults[self.kind].clone())));
            }
            if exists && ui.button(&labels.remove).clicked() {
                action = Some((&labels.remove, None));
            }
        });
        if !name.is_empty() && !valid && !exists {
            ui.label(&labels.invalid);
        }
        if let Some((label, value)) = action {
            match s.edit(label, None, |dm| dm.set_resource_field(id, name, value)) {
                Ok(()) => self.name.clear(),
                Err(e) => s.error(e.to_string()),
            }
        }
    }
}

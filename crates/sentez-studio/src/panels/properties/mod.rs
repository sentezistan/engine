//! The Properties panel: search, collapsible categories, name/value columns and typed editors.

mod collect;
mod components;
mod editors;
mod format;
#[cfg(test)]
mod interaction_tests;
mod mesh_part;
mod prefab;
mod reference;
#[cfg(test)]
mod reflected_tests;
mod resource;
mod tags;

pub(crate) use reference::Candidate;

use crate::config;
use crate::session::EditorSession;
use crate::ui::widgets::{
    column_splitter, icon_button, property_row, reference_picker, section_header, ReferenceChoice,
};
use collect::Row;
use editors::Edit;
use egui::{Rect, Ui};
use reference::ReferenceTarget;
use sentez_types::{InstanceId, Variant};
use std::collections::HashSet;

#[derive(Default)]
struct Collected {
    epoch: u64,
    revision: u64,
    selection: Vec<InstanceId>,
    groups: Vec<(String, Vec<Row>)>,
    tags: tags::Counts,
}
use crate::ui::widgets::color_dialog;
use sentez_types::Color3;

struct ColorEdit {
    selection: Vec<InstanceId>,
    picker: color_dialog::Picker,
    ids: Vec<InstanceId>,
    name: String,
    epoch: u64,
    palette: bool,
    previewed: bool,
}

pub struct Properties {
    color: Option<ColorEdit>,
    custom_colors: Vec<Color3>,
    resource: resource::Editor,
    tags: tags::Editor,
    collected: Collected,
    pub(super) focus_search: bool,
    filter: String,
    closed: HashSet<String>,
    expanded: HashSet<String>,
    selected_row: Option<String>,
    split: f32,
    seeded: bool,
    reference: Option<ReferenceTarget>,
    /// Escape ended a drag whose pointer is still down.
    abandoned: bool,
}

impl Default for Properties {
    fn default() -> Self {
        Self {
            color: None,
            custom_colors: vec![
                Color3::new(1., 1., 1.);
                config::widget_metrics().picker_custom_slots
            ],
            collected: Default::default(),
            resource: Default::default(),
            tags: Default::default(),
            focus_search: false,
            filter: String::new(),
            closed: HashSet::new(),
            expanded: HashSet::new(),
            selected_row: None,
            split: config::properties_layout().name_column_fraction,
            seeded: false,
            reference: None,
            abandoned: false,
        }
    }
}

/// Edits of one property on one set of objects merge into a single undo step.
fn edit_targets(ids: &[InstanceId]) -> Vec<InstanceId> {
    let mut targets = ids.to_vec();
    targets.sort_unstable();
    targets.dedup();
    targets
}

fn edit_key(targets: &[InstanceId], name: &str) -> String {
    format!("{targets:?}.{name}")
}

fn apply(s: &mut EditorSession, ids: &[InstanceId], name: &str, edit: Edit) {
    let targets = edit_targets(ids);
    let key = edit_key(&targets, name);
    if let Some(field) = name.strip_prefix(resource::PREFIX) {
        resource::apply(s, &targets, field, edit, key);
        return;
    }
    let error = s.edit(
        &sentez_types::text::fill("studio_properties.set", &[&name]),
        Some(key),
        |dm| -> Result<(), sentez_dom::DomError> {
            let mut values = Vec::with_capacity(targets.len());
            for id in targets {
                let value = match &edit {
                    Edit::Whole(v) => Some(v.clone()),
                    Edit::Component(i, x) => dm
                        .property(id, name)
                        .and_then(|cur| components::set(&cur, *i, *x)),
                    Edit::Reset => dm
                        .class(id)
                        .and_then(|class| dm.db().default_value(class, name)),
                };
                let v = value.ok_or_else(|| {
                    sentez_dom::DomError::UnknownMember(name.into(), dm.name(id).into())
                })?;
                values.push((id, v));
            }
            dm.set_property_batch(name, values)
        },
    );
    if let Err(e) = error {
        s.error(e.to_string());
    }
}

impl Properties {
    pub(crate) fn pick_parts(&mut self, s: &EditorSession, ids: Vec<InstanceId>) {
        let Some(first) = ids.first() else { return };
        let name = sentez_types::names::Color;
        let Some(Variant::Color3(color)) = s.dm.borrow().property(*first, name) else {
            return;
        };
        self.color = Some(ColorEdit {
            selection: s.selection.clone(),
            ids,
            name: name.into(),
            epoch: s.documents.epoch,
            picker: color_dialog::Picker::new(color),
            palette: false,
            previewed: false,
        });
    }
    pub(crate) fn picking_color(&self) -> bool {
        self.color.is_some()
    }

    pub(crate) fn show_color(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        use color_dialog::Result;
        let Some(edit) = &mut self.color else { return };
        if s.documents.epoch != edit.epoch || s.selection != edit.selection || s.is_playing() {
            if s.documents.epoch == edit.epoch && edit.previewed {
                s.cancel_gesture();
            }
            self.color = None;
            return;
        }
        let Some(event) = edit.picker.show(ctx, &mut self.custom_colors) else {
            return;
        };
        match event {
            Result::Cancel if edit.previewed => s.cancel_gesture(),
            Result::Cancel => {}
            Result::Accept => s.end_gesture(),
            Result::Preview(color) => {
                let value = if edit.palette {
                    Variant::Int(sentez_dom::brick_color::nearest(color))
                } else {
                    Variant::Color3(color)
                };
                s.begin_gesture(&edit_key(&edit_targets(&edit.ids), &edit.name));
                apply(s, &edit.ids, &edit.name, Edit::Whole(value));
                edit.previewed = true;
                return;
            }
        }
        self.color = None;
    }

    pub(crate) fn joint_picker(&self, s: &EditorSession) -> Option<String> {
        let target = self.reference.as_ref()?;
        (target.owners == s.selection
            && target.epoch == s.documents.epoch
            && s.dm
                .borrow()
                .db()
                .is_a(&target.expected_class, sentez_types::names::Attachment))
        .then(|| target.expected_class.clone())
    }
    pub(crate) fn accept_joint(&mut self, s: &mut EditorSession, id: InstanceId) {
        if self
            .joint_picker(s)
            .is_some_and(|class| s.dm.borrow().is_a(id, &class))
        {
            if let Some(target) = self.reference.take() {
                apply(
                    s,
                    &target.owners,
                    &target.property,
                    Edit::Whole(Variant::Ref(Some(id))),
                );
            }
        }
    }
    pub fn title(&self, s: &EditorSession) -> String {
        match s.selection.len() {
            0 => sentez_types::text::get("studio_properties.properties").into(),
            1 => {
                let id = s.selection[0];
                let dm = s.dm.borrow();
                format!(
                    "Properties - {} \"{}\"",
                    dm.class(id).unwrap_or("?"),
                    dm.name(id)
                )
            }
            n => sentez_types::text::fill("studio_properties.properties_selected", &[&n]),
        }
    }

    fn search_box(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let clear = !self.filter.is_empty();
            let width = ui.available_width()
                - if clear {
                    crate::config::panel_metrics().clear_reserved_width
                } else {
                    0.0
                };
            let hint = match crate::shortcuts::label(ui.ctx(), "search.properties")
                .as_ref()
                .filter(|k| !k.is_empty())
            {
                Some(key) => sentez_types::text::fill(
                    "studio_properties.filter_properties_ctrl_shift",
                    &[key],
                ),
                None => sentez_types::text::get("studio_properties.filter_plain").to_owned(),
            };
            let filter = ui.add(
                egui::TextEdit::singleline(&mut self.filter)
                    .hint_text(hint)
                    .desired_width(width),
            );
            if std::mem::take(&mut self.focus_search) {
                filter.request_focus();
            }
            if clear
                && icon_button(
                    ui,
                    "x",
                    crate::config::panel_metrics().clear_button_size,
                    sentez_types::text::get("studio_properties.clear_filter"),
                )
                .clicked()
            {
                self.filter.clear();
            }
        });
        ui.add_space(2.0);
    }

    pub fn show(&mut self, ui: &mut Ui, s: &mut EditorSession) {
        if !std::mem::replace(&mut self.seeded, true) {
            self.closed
                .extend(config::properties_layout().collapsed.iter().cloned());
        }
        self.search_box(ui);
        let ids: Vec<InstanceId> = s.selection.clone();
        if self
            .reference
            .as_ref()
            .is_some_and(|r| r.owners != ids || r.epoch != s.documents.epoch)
        {
            self.reference = None;
        }
        if ids.is_empty() {
            return;
        }
        let needle = self.filter.trim().to_lowercase();
        let revision = s.dm.borrow().revision();
        if self.collected.epoch != s.documents.epoch || self.collected.selection != ids {
            self.tags.clear_draft();
            self.resource = Default::default();
        }
        if self.collected.epoch != s.documents.epoch
            || self.collected.revision != revision
            || self.collected.selection != ids
        {
            self.collected = Collected {
                epoch: s.documents.epoch,
                revision,
                selection: ids.clone(),
                groups: collect::display(s, &ids),
                tags: tags::collect(s, &ids),
            };
        }
        let groups = std::mem::take(&mut self.collected.groups);
        let body = ui.available_rect_before_wrap();
        let mut edits: Vec<(String, Edit)> = Vec::new();
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                if let [id] = ids.as_slice() {
                    mesh_part::show(ui, s, *id, &needle);
                    if needle.is_empty() {
                        self.resource.show(ui, s, *id);
                    }
                }
                for (category, rows) in &groups {
                    let mut rows = rows
                        .iter()
                        .filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle))
                        .peekable();
                    if rows.peek().is_none() {
                        continue;
                    }
                    let open = !needle.is_empty() || !self.closed.contains(category);
                    if section_header(ui, category, open) && !self.closed.remove(category) {
                        self.closed.insert(category.clone());
                    }
                    if !open {
                        continue;
                    }
                    for row in rows {
                        self.row(ui, row, &mut edits, s);
                    }
                }
                self.tags.show(ui, s, &self.collected.tags, &needle);
                if let [id] = ids.as_slice() {
                    prefab::show(ui, s, *id, &needle);
                }
            });
        self.collected.groups = groups;
        if let Some(target) = self.reference.as_mut() {
            let candidates = reference::candidates(s, &target.expected_class, &target.query);
            let mut open = true;
            let choice = reference_picker(
                ui.ctx(),
                &mut open,
                &target.expected_class,
                &mut target.query,
                &candidates,
            );
            let property = target.property.clone();
            if let Some(choice) = choice {
                let reference = match choice {
                    ReferenceChoice::Clear => None,
                    ReferenceChoice::Set(id) => Some(id),
                };
                edits.push((property, Edit::Whole(Variant::Ref(reference))));
                self.reference = None;
            } else if !open {
                self.reference = None;
            }
        }
        column_splitter(ui, ui.id().with("props_split"), body, &mut self.split);
        let (held, escape) =
            ui.input(|i| (i.pointer.primary_down(), i.key_pressed(egui::Key::Escape)));
        self.abandoned &= held;
        if escape && held {
            s.cancel_gesture();
            ui.ctx().stop_dragging();
            self.abandoned = true;
        }
        if !self.abandoned {
            for (name, edit) in edits {
                if held {
                    // Made with the pointer down: part of the running drag.
                    s.begin_gesture(&edit_key(&edit_targets(&ids), &name));
                }
                apply(s, &ids, &name, edit);
            }
        }
        if !held && self.color.is_none() {
            s.end_gesture();
        }
    }

    fn row(
        &mut self,
        ui: &mut Ui,
        row: &Row,
        edits: &mut Vec<(String, Edit)>,
        session: &EditorSession,
    ) {
        let labels = components::labels(row.first());
        let compound = labels.is_some();
        let open = compound && self.expanded.contains(&row.name);
        let rect = self.row_frame(
            ui,
            &row.name,
            0,
            compound.then_some(open),
            row.read_only,
            &row.ty.name,
        );
        if let Some((value_rect, reset)) = rect {
            if reset {
                edits.push((row.name.clone(), Edit::Reset));
            }
            let mut reference_request = false;
            let mut color_request = false;
            if let Some(e) = editors::value(
                ui,
                value_rect,
                row,
                session,
                &mut reference_request,
                &mut color_request,
            ) {
                edits.push((row.name.clone(), e));
            }
            if color_request {
                let (color, palette) = match row.first() {
                    Variant::Int(id) => (sentez_dom::brick_color::resolve(*id).color(), true),
                    Variant::Color3(color) => (*color, false),
                    _ => return,
                };
                self.color = Some(ColorEdit {
                    selection: session.selection.clone(),
                    picker: color_dialog::Picker::new(color),
                    ids: session.selection.clone(),
                    name: row.name.clone(),
                    epoch: session.documents.epoch,
                    palette,
                    previewed: false,
                });
            }
            if reference_request {
                self.reference = Some(ReferenceTarget::new(session, &row.name, &row.ty.name));
            }
        }
        if open {
            let labels = labels.unwrap_or_default();
            for (i, label) in labels.iter().enumerate() {
                let key = format!("{}.{label}", row.name);
                if let Some((value_rect, _)) =
                    self.row_frame(ui, &key, 1, None, row.read_only, label)
                {
                    if let Some(e) = editors::component(ui, value_rect, row, i) {
                        edits.push((row.name.clone(), e));
                    }
                }
            }
        }
    }

    /// Returns the editor bounds and reset action for this row.
    /// `compound` is `Some(open)` when the row can be expanded. `key` identifies the row for
    /// selection and expansion; for child rows the label is `tip`.
    fn row_frame(
        &mut self,
        ui: &mut Ui,
        key: &str,
        depth: usize,
        compound: Option<bool>,
        read_only: bool,
        tip: &str,
    ) -> Option<(Rect, bool)> {
        let selected = self.selected_row.as_deref() == Some(key);
        let can_reset = depth == 0 && !read_only;
        let row = property_row(
            ui, key, depth, self.split, selected, compound, read_only, can_reset, tip,
        );
        let on_name = row
            .response
            .interact_pointer_pos()
            .is_some_and(|p| row.name_rect.contains(p));
        if row.response.clicked() && on_name {
            self.selected_row = Some(key.to_owned());
            if let Some(open) = compound {
                if open {
                    self.expanded.remove(key);
                } else {
                    self.expanded.insert(key.to_owned());
                }
            }
        }
        Some((row.value_rect, row.reset_clicked))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_collision_filter_is_order_independent() {
        let mut session = EditorSession::new();
        session.insert("Part");
        let a = session.primary().unwrap();
        session.insert("Part");
        let b = session.primary().unwrap();
        apply(
            &mut session,
            &[a],
            "CanCollide",
            Edit::Whole(Variant::Bool(false)),
        );
        for ids in [[a, b], [b, a]] {
            assert!(!collect::display(&session, &ids)
                .iter()
                .any(|(_, rows)| rows.iter().any(|row| row.name == "CanQuery")));
        }
    }
    #[test]
    fn collision_controls_query_visibility_and_undo_restores_it() {
        let mut session = EditorSession::new();
        session.insert("Part");
        let id = session.primary().unwrap();
        let visible = |s: &EditorSession| {
            collect::display(s, &[id])
                .iter()
                .any(|(_, rows)| rows.iter().any(|row| row.name == "CanQuery"))
        };
        assert!(!visible(&session));
        apply(
            &mut session,
            &[id],
            "CanCollide",
            Edit::Whole(Variant::Bool(false)),
        );
        assert!(visible(&session));
        assert!(session.history.undo(&mut session.dm.borrow_mut()));
        assert!(!visible(&session));
    }
    #[test]
    fn reset_uses_each_instances_reflection_default() {
        let mut session = EditorSession::new();
        session.insert("Part");
        let part = session.primary().expect("insert selects the new Part");
        session
            .dm
            .borrow_mut()
            .set_property(part, "Transparency", Variant::Float(0.75))
            .unwrap();
        apply(&mut session, &[part], "Transparency", Edit::Reset);
        assert_eq!(
            session.dm.borrow().property(part, "Transparency"),
            Some(Variant::Float(0.0))
        );
        assert!(session.history.undo(&mut session.dm.borrow_mut()));
        assert_eq!(
            session.dm.borrow().property(part, "Transparency"),
            Some(Variant::Float(0.75))
        );
    }
}
#[cfg(test)]
mod batch_tests {
    use super::*;
    #[test]
    fn palette_batch_undo_restores_each_original_color() {
        let mut s = EditorSession::new();
        let [a, b] = std::array::from_fn(|_| {
            s.insert("Part");
            s.primary().unwrap()
        });
        let custom = Variant::Color3(sentez_types::Color3::from_rgb(18, 92, 131));
        s.dm.borrow_mut()
            .set_property(a, "Color", custom.clone())
            .unwrap();
        let original = s.dm.borrow().property(b, "Color");
        apply(
            &mut s,
            &[b, a, a],
            "BrickColor",
            Edit::Whole(Variant::Int(21)),
        );
        s.undo();
        assert_eq!(s.dm.borrow().property(a, "Color"), Some(custom));
        assert_eq!(s.dm.borrow().property(b, "Color"), original);
        s.redo();
        for id in [a, b] {
            assert_eq!(
                s.dm.borrow().property(id, "BrickColor"),
                Some(Variant::Int(21))
            );
        }
        apply(&mut s, &[a, b], "BrickColor", Edit::Reset);
        assert_eq!(s.dm.borrow().property(a, "Color"), original);
    }

    #[test]
    fn batch_invalid_second() {
        let mut s = EditorSession::new();
        s.insert("Part");
        let a = s.primary().unwrap();
        s.insert("Folder");
        let b = s.primary().unwrap();
        let rev = s.dm.borrow().revision();
        let before = s.dm.borrow().property(a, "Anchored").unwrap();
        apply(
            &mut s,
            &[a, b],
            "Anchored",
            Edit::Whole(Variant::Bool(before != Variant::Bool(true))),
        );
        assert_eq!(s.dm.borrow().revision(), rev);
    }
    #[test]
    fn batch_distinct_sets() {
        let mut s = EditorSession::new();
        let [a, b, c] = std::array::from_fn(|_| {
            s.insert("Part");
            s.primary().unwrap()
        });
        for (ids, v) in [([a, b], "first"), ([a, c], "second")] {
            apply(&mut s, &ids, "Name", Edit::Whole(Variant::String(v.into())));
        }
        s.undo();
        assert_eq!(s.dm.borrow().name(a), "first");
        assert_eq!(s.dm.borrow().name(b), "first");
        s.undo();
        assert_eq!(s.dm.borrow().name(a), "Part");
    }
    #[test]
    fn batch_invalid_replay() {
        let mut s = EditorSession::new();
        let [a, b] = std::array::from_fn(|_| {
            s.insert("Part");
            s.primary().unwrap()
        });
        apply(
            &mut s,
            &[a, b],
            "Name",
            Edit::Whole(Variant::String("new".into())),
        );
        s.dm.borrow_mut().destroy(a);
        s.undo();
        assert!(!s.history.can_redo());
        assert_eq!(s.dm.borrow().name(b), "new");
    }
}

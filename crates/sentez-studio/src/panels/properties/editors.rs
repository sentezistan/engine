//! Value editors per type: each draws into the value column and reports an edit.

use super::collect::Row;
use super::{components, format};
use crate::config;
use crate::session::EditorSession;
use crate::ui::rgb;
use crate::ui::widgets::{
    bitset_editor, brick_color_editor, cell, checkbox, color_sequence_editor, dropdown,
    number_sequence_editor, number_slider, property_text, swatch_picker, CellEvent, CheckState,
};
use egui::{Color32, Id, Rect, Sense, Ui, Vec2};
use sentez_reflection::ValueCategory;
use sentez_types::{Color3, EnumValue, Variant};

/// What the user changed. Component edits are applied per instance so multi-selections keep
/// the components they did not touch.
pub enum Edit {
    Whole(Variant),
    Component(usize, f64),
    Reset,
}

fn scrub_step(v: &Variant, index: usize) -> f64 {
    match v {
        Variant::Color3(_) => crate::config::panel_metrics().whole_component_step,
        Variant::UDim(_) | Variant::UDim2(_) => {
            if index % 2 == 1 {
                crate::config::panel_metrics().whole_component_step
            } else {
                crate::config::panel_metrics().scale_step
            }
        }
        Variant::CFrame(_) if index >= 3 => crate::config::panel_metrics().whole_component_step,
        _ => crate::config::panel_metrics().float_step,
    }
}

/// Fractional drag distance is kept between frames so slow integer scrubbing still moves.
fn scrub_amount(ui: &Ui, id: Id, dx: f32, step: f64, whole: bool) -> f64 {
    let key = id.with("scrub");
    let acc = ui.memory(|m| m.data.get_temp::<f64>(key)).unwrap_or(0.0) + dx as f64 * step;
    if whole {
        let n = acc.trunc();
        ui.memory_mut(|m| m.data.insert_temp(key, acc - n));
        n
    } else {
        ui.memory_mut(|m| m.data.remove::<f64>(key));
        (acc * crate::config::panel_metrics().scrub_rounding_factor).round()
            / crate::config::panel_metrics().scrub_rounding_factor
    }
}

fn ink(read_only: bool) -> Color32 {
    let c = &config::theme().colors;
    rgb(if read_only { c.text_dim } else { c.text })
}

fn number_cell(ui: &mut Ui, id: Id, rect: Rect, text: &str, read_only: bool) -> CellEvent {
    cell(ui, id, rect, text, ink(read_only), !read_only, true)
}

fn enum_dropdown(ui: &mut Ui, id: Id, rect: Rect, row: &Row, e: &EnumValue) -> Option<Edit> {
    let db = sentez_reflection::embedded();
    let info = db.enum_info(&e.enum_name)?;
    let items: Vec<String> = info.items.iter().map(|i| i.name.clone()).collect();
    let selected = info.items.iter().position(|i| i.value == e.value);
    let mixed = row.mixed();
    let shown = if mixed {
        String::new()
    } else {
        selected.map_or_else(|| e.value.to_string(), |i| items[i].clone())
    };
    let chosen = dropdown(
        ui,
        id,
        rect,
        &shown,
        &items,
        selected.filter(|_| !mixed),
        !row.read_only,
    )?;
    Some(Edit::Whole(Variant::Enum(EnumValue::new(
        e.enum_name.clone(),
        info.items[chosen].value,
    ))))
}

fn compound_cell(ui: &mut Ui, id: Id, rect: Rect, row: &Row, text_rect: Rect) -> Option<Edit> {
    let v = row.first();
    let text = if row.mixed() {
        String::new()
    } else {
        let display = crate::units::scaled(&row.name, v.clone(), crate::units::world_to_meters());
        let mut summary = format::summary(&display).unwrap_or_default();
        if matches!(v, Variant::Vector3(_)) && crate::units::component_scale(&row.name, v, 0) != 1.
        {
            summary.push_str(&crate::config::ribbon().snap.move_suffix);
        }
        summary
    };
    match cell(
        ui,
        id,
        text_rect,
        &text,
        ink(row.read_only),
        !row.read_only,
        false,
    ) {
        CellEvent::Commit(t) => {
            let raw = t.trim_end_matches(crate::config::ribbon().snap.move_suffix.as_str());
            format::parse_compound(v, raw).map(|value| {
                Edit::Whole(crate::units::scaled(
                    &row.name,
                    value,
                    crate::units::world(1.),
                ))
            })
        }
        _ => {
            let _ = rect;
            None
        }
    }
}

/// The editor for a whole row.
pub fn value(
    ui: &mut Ui,
    rect: Rect,
    row: &Row,
    session: &EditorSession,
    reference_request: &mut bool,
) -> Option<Edit> {
    let id = ui.id().with(("prop", &row.name));
    let mixed = row.mixed();
    let enabled = !row.read_only;
    if row.ty.name == sentez_types::names::BrickColor {
        if let Variant::Int(color) = row.first() {
            return brick_color_editor(ui, id, rect, *color, mixed, enabled)
                .map(|value| Edit::Whole(Variant::Int(value)));
        }
    }
    if row.ty.name == sentez_types::names::Font {
        if let Variant::String(current) = row.first() {
            let fonts = &config::property_editors().font;
            let project = sentez_render::gui::project_fonts(ui.ctx());
            let items: Vec<String> = fonts
                .iter()
                .map(|font| font.name.clone())
                .chain(project.iter().cloned())
                .collect();
            let values: Vec<_> = fonts
                .iter()
                .map(|font| &font.value)
                .chain(project.iter())
                .collect();
            let selected = values.iter().position(|value| *value == current);
            let shown = if mixed { "" } else { current.as_str() };
            return dropdown(
                ui,
                id,
                rect,
                shown,
                &items,
                selected.filter(|_| !mixed),
                enabled,
            )
            .map(|index| Edit::Whole(Variant::String(values[index].clone())));
        }
    }
    if let Some(spec) = config::properties_layout().slider(&row.name) {
        if let Some(current) = row.first().as_f64() {
            return number_slider(ui, id, rect, current, spec, mixed, enabled).map(|value| {
                if matches!(row.first(), Variant::Int(_)) {
                    Edit::Whole(Variant::Int(value.round() as i64))
                } else {
                    Edit::Whole(Variant::Float(value))
                }
            });
        }
    }
    match (row.first(), row.ty.category) {
        (Variant::Bool(b), _) => {
            let state = if mixed {
                CheckState::Mixed
            } else if *b {
                CheckState::On
            } else {
                CheckState::Off
            };
            let inset = Rect::from_min_max(
                rect.min + Vec2::new(crate::config::panel_metrics().editor_inset, 0.0),
                rect.max,
            );
            checkbox(ui, inset, state, enabled)
                .clicked()
                .then_some(Edit::Whole(Variant::Bool(mixed || !*b)))
        }
        (Variant::Int(i), _) => {
            let text = if mixed { String::new() } else { i.to_string() };
            match number_cell(ui, id, rect, &text, row.read_only) {
                CellEvent::Commit(t) => {
                    format::parse_number(&t).map(|x| Edit::Whole(Variant::Int(x.round() as i64)))
                }
                CellEvent::Scrub(dx) => {
                    let n = scrub_amount(
                        ui,
                        id,
                        dx,
                        crate::config::panel_metrics().integer_step,
                        true,
                    );
                    (n != 0.0).then(|| Edit::Whole(Variant::Int(*i + n as i64)))
                }
                CellEvent::Idle => None,
            }
        }
        (Variant::Float(f), _) => {
            let text = if mixed {
                String::new()
            } else {
                format::number(*f)
            };
            match number_cell(ui, id, rect, &text, row.read_only) {
                CellEvent::Commit(t) => {
                    format::parse_number(&t).map(|x| Edit::Whole(Variant::Float(x)))
                }
                CellEvent::Scrub(dx) => {
                    let d =
                        scrub_amount(ui, id, dx, crate::config::panel_metrics().float_step, false);
                    (d != 0.0).then(|| {
                        Edit::Whole(Variant::Float(
                            ((*f + d) * crate::config::panel_metrics().scrub_rounding_factor)
                                .round()
                                / crate::config::panel_metrics().scrub_rounding_factor,
                        ))
                    })
                }
                CellEvent::Idle => None,
            }
        }
        (Variant::String(cur) | Variant::Content(cur), _) => {
            let mut rect = rect;
            if enabled
                && matches!(
                    row.ty.name.as_str(),
                    "Content" | sentez_types::names::ContentId
                )
            {
                if let Some(path) = ui
                    .interact(rect, id.with("asset_drop"), Sense::hover())
                    .dnd_release_payload::<crate::panels::assets::AssetPath>()
                {
                    return crate::panels::assets::reference(session, &path.0)
                        .map(|key| Edit::Whole(Variant::Content(key)));
                }
                let mut button = rect;
                button.min.x = button.max.x - crate::config::panel_metrics().picker_button_width;
                rect.max.x = button.min.x;
                if let Some(id) = crate::panels::assets::picker(ui, button, session) {
                    return Some(Edit::Whole(Variant::Content(id)));
                }
            }
            let text = if mixed { "" } else { cur.as_str() };
            match cell(ui, id, rect, text, ink(row.read_only), enabled, false) {
                CellEvent::Commit(t) if t != *cur || mixed => {
                    Some(Edit::Whole(match row.first() {
                        Variant::Content(_) => Variant::Content(t),
                        _ => Variant::String(t),
                    }))
                }
                _ => None,
            }
        }
        (Variant::Color3(c), _) => {
            let picked = swatch_picker(
                ui,
                id.with("swatch"),
                rect,
                (!mixed).then_some([c.r, c.g, c.b]),
                enabled,
            )
            .map(|v| Edit::Whole(Variant::Color3(Color3::new(v[0], v[1], v[2]))));
            let text_rect = Rect::from_min_max(
                rect.min + Vec2::new(crate::config::panel_metrics().component_text_x, 0.0),
                rect.max,
            );
            picked.or_else(|| compound_cell(ui, id, rect, row, text_rect))
        }
        (Variant::Enum(e), ValueCategory::Enum) => enum_dropdown(ui, id, rect, row, e),
        (Variant::NumberSequence(sequence), _) => {
            number_sequence_editor(ui, id, rect, sequence, enabled)
                .map(|value| Edit::Whole(Variant::NumberSequence(value)))
        }
        (Variant::ColorSequence(sequence), _) => {
            color_sequence_editor(ui, id, rect, sequence, enabled)
                .map(|value| Edit::Whole(Variant::ColorSequence(value)))
        }
        (Variant::Faces(faces), _) => bitset_editor(
            ui,
            id,
            rect,
            &sentez_types::Faces::NAMES,
            faces.0,
            mixed,
            enabled,
        )
        .map(|bits| Edit::Whole(Variant::Faces(sentez_types::Faces(bits)))),
        (Variant::Axes(axes), _) => bitset_editor(
            ui,
            id,
            rect,
            &sentez_types::Axes::NAMES,
            axes.0,
            mixed,
            enabled,
        )
        .map(|bits| Edit::Whole(Variant::Axes(sentez_types::Axes(bits)))),
        (v, _) if components::labels(v).is_some() => compound_cell(ui, id, rect, row, rect),
        (Variant::Ref(r), _) => {
            let name = match r {
                Some(_) if mixed => String::new(),
                Some(id) => {
                    let dm = session.dm.borrow();
                    if dm.exists(*id) {
                        format!(
                            "{} ({})",
                            dm.name(*id),
                            dm.class(*id).unwrap_or(sentez_types::names::Instance)
                        )
                    } else {
                        format!("{id} (destroyed)")
                    }
                }
                None => "nil".into(),
            };
            let response = ui.interact(
                rect,
                id.with("reference"),
                if enabled {
                    Sense::click()
                } else {
                    Sense::hover()
                },
            );
            property_text(ui, rect, &name, ink(!enabled));
            if response.clicked() {
                *reference_request = true;
            }
            None
        }
        (other, _) => {
            property_text(ui, rect, &format!("<{}>", other.type_name()), ink(true));
            None
        }
    }
}

/// The editor for component `index` of a compound row.
pub fn component(ui: &mut Ui, rect: Rect, row: &Row, index: usize) -> Option<Edit> {
    let id = ui.id().with(("prop", &row.name, index));
    let comp = |v: &Variant| components::get(v).and_then(|n| n.get(index).copied());
    let scale = crate::units::component_scale(&row.name, row.first(), index);
    let suffix = if scale == 1. {
        ""
    } else {
        crate::config::ribbon().snap.move_suffix.as_str()
    };
    let current = comp(row.first())?;
    let mixed = row.values.iter().skip(1).any(|v| comp(v) != Some(current));
    let text = if mixed {
        String::new()
    } else {
        format!("{}{suffix}", format::number(current * scale))
    };
    match number_cell(ui, id, rect, &text, row.read_only) {
        CellEvent::Commit(t) => format::parse_number(t.trim_end_matches(suffix))
            .map(|x| Edit::Component(index, x / scale)),
        CellEvent::Scrub(dx) => {
            let step = scrub_step(row.first(), index);
            let d = scrub_amount(
                ui,
                id,
                dx,
                step,
                step >= crate::config::panel_metrics().whole_component_step,
            );
            (d != 0.0).then_some(Edit::Component(index, current + d / scale))
        }
        CellEvent::Idle => None,
    }
}

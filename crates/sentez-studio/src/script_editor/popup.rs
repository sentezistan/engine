//! Completion list and signature-help box, drawn next to the caret.

use super::completion::{Completion, Item, ItemKind};
use super::signature::Signature;
use crate::config;
use crate::ui::rgb;
use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Area, Color32, FontId, Frame, Id, Order, Pos2, Sense, Vec2};

#[derive(Clone)]
pub struct CompletionState {
    pub completion: Completion,
    pub selected: usize,
}

fn glyph(kind: ItemKind) -> (&'static str, config::Rgb) {
    let g = &config::script_editor().popup.glyph;
    let spec = match kind {
        ItemKind::Local => &g.local,
        ItemKind::Function | ItemKind::Method => &g.function,
        ItemKind::Property => &g.property,
        ItemKind::Event => &g.event,
        ItemKind::Enum | ItemKind::EnumItem => &g.enumeration,
        ItemKind::Service | ItemKind::Class => return (sentez_types::names::C, g.class_color),
        ItemKind::Global => &g.global,
        ItemKind::Keyword | ItemKind::Snippet => &g.keyword,
    };
    (spec.letter.as_str(), spec.color)
}

/// Returns the item chosen with the mouse, if any.
pub fn show_completion(
    ctx: &egui::Context,
    at: Pos2,
    state: &mut CompletionState,
    font: &FontId,
) -> Option<Item> {
    let c = &config::theme().colors;
    let mut picked = None;
    let rows = state
        .completion
        .items
        .len()
        .min(config::script_editor().popup.max_rows);
    let first = state
        .selected
        .saturating_sub(rows.saturating_sub(1))
        .min(state.completion.items.len().saturating_sub(rows));
    let first = if state.selected < first + rows {
        first
    } else {
        state.selected + 1 - rows
    };
    Area::new(Id::new("script_completion"))
        .order(Order::Foreground)
        .fixed_pos(at)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(rgb(c.panel))
                .inner_margin(2.0)
                .show(ui, |ui| {
                    ui.set_width(config::script_editor().popup.width);
                    ui.spacing_mut().item_spacing.y = 0.0;
                    for (i, item) in state
                        .completion
                        .items
                        .iter()
                        .enumerate()
                        .skip(first)
                        .take(rows)
                    {
                        let (rect, resp) = ui.allocate_exact_size(
                            Vec2::new(
                                ui.available_width(),
                                font.size + config::script_editor().popup.row_padding,
                            ),
                            Sense::click(),
                        );
                        if i == state.selected {
                            ui.painter().rect_filled(rect, 2.0, rgb(c.select_bg));
                        } else if resp.hovered() {
                            ui.painter().rect_filled(rect, 2.0, rgb(c.hover_bg));
                        }
                        let (g, col) = glyph(item.kind);
                        ui.painter().text(
                            rect.left_center()
                                + Vec2::new(config::script_editor().popup.glyph_x, 0.0),
                            Align2::CENTER_CENTER,
                            g,
                            font.clone(),
                            rgb(col),
                        );
                        ui.painter().text(
                            rect.left_center()
                                + Vec2::new(config::script_editor().popup.label_x, 0.0),
                            Align2::LEFT_CENTER,
                            &item.label,
                            font.clone(),
                            rgb(c.text),
                        );
                        let detail: String = item
                            .detail
                            .chars()
                            .take(config::script_editor().popup.detail_max_chars)
                            .collect();
                        ui.painter().text(
                            rect.right_center()
                                - Vec2::new(config::script_editor().popup.detail_right, 0.0),
                            Align2::RIGHT_CENTER,
                            detail,
                            FontId::proportional(font.size - 2.0),
                            rgb(c.text_dim),
                        );
                        if resp.clicked() {
                            picked = Some(item.clone());
                        }
                    }
                });
        });
    picked
}

pub fn show_signature(ctx: &egui::Context, above: Pos2, sig: &Signature, font: &FontId) {
    let c = &config::theme().colors;
    let mut job = LayoutJob::default();
    let normal = TextFormat {
        font_id: font.clone(),
        color: rgb(c.text_dim),
        ..Default::default()
    };
    let active = TextFormat {
        font_id: font.clone(),
        color: Color32::WHITE,
        underline: egui::Stroke::new(1.0_f32, Color32::WHITE),
        ..Default::default()
    };
    let open = sig.label.find('(').unwrap_or(0);
    job.append(
        &sig.label[..=open.min(sig.label.len() - 1)],
        0.0,
        normal.clone(),
    );
    let mut rest = &sig.label[(open + 1).min(sig.label.len())..];
    for (i, p) in sig.params.iter().enumerate() {
        if let Some(pos) = rest.find(p.as_str()) {
            job.append(&rest[..pos], 0.0, normal.clone());
            job.append(
                p,
                0.0,
                if i == sig.active {
                    active.clone()
                } else {
                    normal.clone()
                },
            );
            rest = &rest[pos + p.len()..];
        }
    }
    job.append(rest, 0.0, normal);
    Area::new(Id::new("script_signature"))
        .order(Order::Foreground)
        .pivot(Align2::LEFT_BOTTOM)
        .fixed_pos(above)
        .show(ctx, |ui| {
            Frame::popup(ui.style())
                .fill(rgb(c.panel))
                .inner_margin(config::script_editor().popup.tooltip_margin)
                .show(ui, |ui| {
                    ui.label(job);
                });
        });
}

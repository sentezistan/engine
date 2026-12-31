//! Paints screen GUI from `sentez_dom::gui`, shared by the editor viewport and the player.

use egui::text::LayoutJob;
use egui::{Align, Color32, FontId, Painter, Rect};
#[cfg(test)]
use sentez_dom::gui::layout;
use sentez_dom::gui::{screens, Element};
use sentez_dom::DataModel;
use sentez_types::{names, InstanceId, Variant, Vector2};
#[cfg(feature = "egui-gpu")]
mod canvas_gpu;
mod canvas_group;
#[cfg(feature = "egui-gpu")]
pub use canvas_gpu::begin_frame as begin_canvas_frame;
use canvas_group::Tint;
mod clip;
mod font_face;
mod gui_object;
use clip::*;
pub use font_face::{field_family, font_revision, project_fonts};
use gui_object::*;
mod rich_text;
mod text_label;
mod text_layout;
use text_label::text;
pub use text_label::{placeholder, text_style};
pub use text_layout::{field_size, layout_gui, publish_text};
mod image_label;
pub use crate::image_cache::synchronous_images;
use image_label::*;
pub use image_label::{set_assets, texture as project_texture};
mod scrolling_frame;
use scrolling_frame::*;

fn screen_rect(r: sentez_types::Rect, origin: egui::Vec2) -> Rect {
    Rect::from_min_max(egui::pos2(r.min.x, r.min.y), egui::pos2(r.max.x, r.max.y)).translate(origin)
}

fn background(dm: &DataModel, id: InstanceId) -> Color32 {
    color(
        dm,
        id,
        names::BackgroundColor3,
        names::BackgroundTransparency,
    )
}

fn is_text(dm: &DataModel, id: InstanceId) -> bool {
    dm.is_a(id, names::TextLabel) || dm.is_a(id, names::TextButton) || dm.is_a(id, names::TextBox)
}

fn element(
    painter: &Painter,
    origin: egui::Vec2,
    dm: &DataModel,
    e: &Element,
    editing: Option<InstanceId>,
    tint: Tint,
) {
    if tint.invisible() {
        return;
    }
    let label = is_text(dm, e.id);
    let screen = |r| screen_rect(r, origin);
    let clip = screen(e.clip);
    if !clip.is_positive() {
        return;
    }
    let painter = painter.with_clip_rect(clip);
    let bounds = screen(e.rect);
    let fill = tint.apply(background(dm, e.id));
    let mut outlines = e.masks.iter().map(|m| rounded(screen(m.rect), m.radius));
    let mask = outlines.next().map_or_else(Vec::new, |first| {
        outlines.fold(first, |shape, outline| within(shape, &outline))
    });
    if !e.masks.is_empty() && mask.is_empty() {
        return;
    }
    if bounds.is_positive() && fill != Color32::TRANSPARENT {
        if !mask.is_empty() {
            let outline = rounded(bounds, e.radius);
            painter.add(egui::Shape::convex_polygon(
                within(outline, &mask),
                fill,
                egui::Stroke::NONE,
            ));
        } else if e.radius == [0.; 4] {
            painter.rect_filled(bounds, 0.0, fill);
        } else {
            let outline = rounded(bounds, e.radius);
            painter.add(egui::Shape::convex_polygon(
                outline,
                fill,
                egui::Stroke::NONE,
            ));
        }
    }
    if dm.is_a(e.id, names::ImageLabel) || dm.is_a(e.id, names::ImageButton) {
        image(&painter, dm, e, bounds, &mask, tint);
    }
    if label && editing != Some(e.id) {
        let content = screen(sentez_dom::gui::padded(dm, e.id, e.rect));
        text(&painter, dm, e.id, content, &mask, tint);
    }
}

/// Measure transient placements without publishing properties or mutating the model.
pub fn preview_gui(
    ctx: &egui::Context,
    dm: &DataModel,
    roots: &[InstanceId],
    size: Vector2,
    preview: &[sentez_dom::gui::Placement],
) -> Vec<Element> {
    sentez_dom::gui::layout_measured(dm, roots, size, preview, &text_layout::Metrics(ctx))
}

/// Lays the screen GUI out over `rect` and paints it back to front.
pub fn paint(painter: &Painter, rect: Rect, dm: &DataModel, playing: bool) {
    let size = Vector2::new(rect.width(), rect.height());
    paint_elements(
        painter,
        rect,
        dm,
        &preview_gui(painter.ctx(), dm, &screens(dm, playing), size, &[]),
    );
}
pub fn paint_elements(painter: &Painter, rect: Rect, dm: &DataModel, elements: &[Element]) {
    paint_editable(painter, rect, dm, elements, None);
}

/// Leave the active text field to the editor overlay.
pub fn paint_editable(
    painter: &Painter,
    rect: Rect,
    dm: &DataModel,
    elements: &[Element],
    editing: Option<InstanceId>,
) {
    let mut bars = Vec::new();
    canvas_group::paint_batches(painter, rect, dm, elements, editing, &mut bars);
    for e in bars {
        let screen = |r| screen_rect(r, rect.min.to_vec2());
        let clip = screen(e.clip);
        if clip.is_positive() {
            scroll_bars(
                &painter.with_clip_rect(clip),
                dm,
                e,
                screen(e.rect),
                Tint::for_element(dm, e),
            );
        }
    }
}

#[cfg(test)]
mod tests;

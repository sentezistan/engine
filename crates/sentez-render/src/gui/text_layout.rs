//! The editor and Play publish the same logical text extents used by painting.
use super::rich_text::Runs;
use super::*;
use std::sync::Arc;

#[cfg(test)]
mod tests;

#[derive(Default, Clone)]
struct Fits {
    pass: u64,
    sizes: std::collections::HashMap<egui::Id, u16>,
}

fn cached_size(ctx: &egui::Context, key: egui::Id, compute: impl FnOnce() -> u16) -> u16 {
    // Keep only one pass of probes. Font layout must run outside the context data lock.
    let pass = ctx.cumulative_pass_nr();
    let cache = egui::Id::new("gui-scaled-sizes");
    let hit = ctx.data_mut(|data| {
        let fits = data.get_temp_mut_or_default::<Fits>(cache);
        if fits.pass != pass {
            fits.sizes.clear();
            fits.pass = pass;
        }
        fits.sizes.get(&key).copied()
    });
    hit.unwrap_or_else(|| {
        let size = compute();
        ctx.data_mut(|data| {
            data.get_temp_mut_or_default::<Fits>(cache)
                .sizes
                .insert(key, size);
        });
        size
    })
}

#[derive(Clone, Copy, Default)]
pub(super) struct Ink {
    pub bold: bool,
    pub join: rich_text::Join,
    pub stroke: Option<egui::Stroke>,
}
pub(super) struct Layout {
    pub galley: Arc<egui::Galley>,
    pub ink: Vec<Ink>,
    pub size: f32,
    pub vertical: Align,
    pub color: Color32,
    placeholder: bool,
}

fn fits(galley: &egui::Galley, bounds: egui::Vec2) -> bool {
    galley.size().x.ceil() <= bounds.x.ceil() && galley.size().y.ceil() <= bounds.y.ceil()
}

pub(super) fn measure(
    ctx: &egui::Context,
    dm: &DataModel,
    id: InstanceId,
    bounds: egui::Vec2,
    group: Tint,
) -> Option<Layout> {
    measure_value(ctx, dm, id, bounds, group, None)
}

/// Focused fields display literal markup so the caret follows the source.
pub fn field_size(
    ctx: &egui::Context,
    dm: &DataModel,
    id: InstanceId,
    bounds: egui::Vec2,
    value: &str,
) -> f32 {
    measure_value(ctx, dm, id, bounds, Tint::WHITE, Some(value)).map_or_else(
        || {
            let (min, max) = sentez_dom::gui::text_size_bounds(dm, id);
            (dm.property(id, names::TextSize)
                .and_then(|v| v.as_f64())
                .unwrap_or_default() as f32)
                .clamp(f32::from(min), f32::from(max))
        },
        |l| l.size,
    )
}

fn measure_value(
    ctx: &egui::Context,
    dm: &DataModel,
    id: InstanceId,
    bounds: egui::Vec2,
    group: Tint,
    editing: Option<&str>,
) -> Option<Layout> {
    let Variant::String(mut value) = dm.property(id, names::Text)? else {
        return None;
    };
    let (mut color, horizontal, vertical) = text_label::base_style(dm, id);
    if let Some(raw) = editing {
        value = raw.to_owned();
    }
    let placeholder = value.is_empty();
    if placeholder {
        (value, color) = text_label::base_placeholder(dm, id)?;
    }
    let flag = |key: &str| {
        dm.property(id, key)
            .and_then(|v| v.as_bool())
            .unwrap_or_default()
    };
    let scaled = flag(names::TextScaled);
    let wrapped = scaled || flag(names::TextWrapped);
    let (floor, cap) = sentez_dom::gui::text_size_bounds(dm, id);
    let rich = editing.is_none() && !placeholder && flag(names::RichText);
    let face = font_face::resolve(ctx, dm, id);
    let key = scaled.then(|| {
        egui::Id::new((
            &value,
            floor,
            cap,
            rich,
            bounds.x.to_bits(),
            bounds.y.to_bits(),
            ctx.pixels_per_point().to_bits(),
            horizontal,
            &face.family,
            &face.bold_family,
        ))
    });
    let runs = Runs::new(value, rich);
    if runs.text.is_empty() {
        return None;
    }
    let mut job = LayoutJob {
        halign: horizontal,
        ..Default::default()
    };
    if wrapped {
        job.wrap.max_width = bounds.x.max(0.);
    }
    job.text = runs.text;
    let mut ink = Vec::new();
    for (byte_range, style) in &runs.spans {
        ink.push(Ink {
            bold: (style.bold || face.bold) && (style.monospace || face.bold_family.is_none()),
            join: style.join,
            stroke: style.outline(color, group),
        });
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.,
            byte_range: byte_range.clone(),
            format: style.format(1., color, group),
        });
    }

    let set_size = |job: &mut LayoutJob, size: f32| {
        for (section, (_, style)) in job.sections.iter_mut().zip(&runs.spans) {
            let mut format = style.format(size, color, group);
            if format.font_id.family == egui::FontFamily::Proportional {
                format.font_id.family = if style.bold || face.bold {
                    face.bold_family.as_ref().unwrap_or(&face.family).clone()
                } else {
                    face.family.clone()
                };
            }
            format.italics |= face.italic;
            section.format = format;
        }
    };
    let size = if let Some(key) = key {
        f32::from(cached_size(ctx, key, || {
            ctx.fonts(|fonts| {
                let (mut low, mut high) = (floor, cap);
                while low < high {
                    let mid = low + (high - low).div_ceil(2);
                    set_size(&mut job, f32::from(mid));
                    let probe = fonts.layout_job(job.clone());
                    if fits(&probe, bounds) {
                        low = mid;
                    } else {
                        high = mid - 1;
                    }
                }
                low
            })
        }))
    } else {
        let size = dm
            .property(id, names::TextSize)
            .and_then(|v| v.as_f64())
            .unwrap_or_default() as f32;
        size.clamp(f32::from(floor), f32::from(cap))
    };
    set_size(&mut job, size);
    let galley = ctx.fonts(|fonts| fonts.layout_job(job));
    Some(Layout {
        size,
        galley,
        ink,
        vertical,
        color: group.apply(color),
        placeholder,
    })
}

/// Refresh script-visible properties after layout, without publishing placeholder hints.
pub fn publish_text(ctx: &egui::Context, dm: &mut DataModel, elements: &[Element]) {
    for e in elements {
        Metrics(ctx).publish(
            dm,
            e.id,
            Vector2::new(e.rect.max.x - e.rect.min.x, e.rect.max.y - e.rect.min.y),
        );
    }
}

use sentez_dom::gui::TextMetrics;
pub(super) struct Metrics<'a>(pub &'a egui::Context);

/// Lay out a screen with host fonts and publish hidden text as well as visible text.
pub fn layout_gui(
    ctx: &egui::Context,
    dm: &mut DataModel,
    roots: &[InstanceId],
    size: Vector2,
) -> Vec<Element> {
    sentez_dom::gui::layout_with_metrics(dm, roots, size, Some(&Metrics(ctx)))
}

impl TextMetrics for Metrics<'_> {
    fn intrinsic(
        &self,
        dm: &DataModel,
        id: InstanceId,
        available: Vector2,
        auto_x: bool,
    ) -> Vector2 {
        if !is_text(dm, id) {
            return Vector2::ZERO;
        }
        let width = if auto_x { f32::INFINITY } else { available.x };
        measure(self.0, dm, id, egui::vec2(width, available.y), Tint::WHITE).map_or(
            Vector2::ZERO,
            |layout| {
                let size = layout.galley.size();
                Vector2::new(size.x.ceil(), size.y.ceil())
            },
        )
    }
    fn publish(&self, dm: &mut DataModel, id: InstanceId, size: Vector2) {
        if !is_text(dm, id) {
            return;
        }
        let content = sentez_dom::gui::padded(dm, id, sentez_types::Rect::new(Vector2::ZERO, size));
        let bounds = egui::vec2(content.max.x - content.min.x, content.max.y - content.min.y);
        let layout = measure(self.0, dm, id, bounds, Tint::WHITE).filter(|l| !l.placeholder);
        let (size, content, fit) = layout.map_or((Vector2::ZERO, String::new(), true), |l| {
            let g = l.galley;
            (
                Vector2::new(g.size().x.ceil(), g.size().y.ceil()),
                g.text().to_owned(),
                fits(&g, bounds),
            )
        });
        for (key, value) in [
            (names::TextBounds, Variant::Vector2(size)),
            (names::ContentText, Variant::String(content)),
            (names::TextFits, Variant::Bool(fit)),
        ] {
            if dm.property(id, key).as_ref() != Some(&value) {
                let _ = dm.set_runtime_property(id, key, value);
            }
        }
    }
}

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

pub(super) struct Layout {
    pub galley: Arc<egui::Galley>,
    pub bold: Vec<bool>,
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
    let Variant::String(mut value) = dm.property(id, names::Text)? else {
        return None;
    };
    let (mut color, horizontal, vertical) = text_label::base_style(dm, id);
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
    let rich = !placeholder && flag(names::RichText);
    let key = scaled.then(|| {
        egui::Id::new((
            &value,
            rich,
            bounds.x.to_bits(),
            bounds.y.to_bits(),
            ctx.pixels_per_point().to_bits(),
            horizontal,
        ))
    });
    let runs = Runs::new(value, rich);
    if runs.text.is_empty() {
        return None;
    }
    let mut job = LayoutJob::default();
    job.halign = horizontal;
    if wrapped {
        job.wrap.max_width = bounds.x.max(0.);
    }
    job.text = runs.text;
    let mut bold = Vec::new();
    for (byte_range, style) in &runs.spans {
        bold.push(style.bold);
        job.sections.push(egui::text::LayoutSection {
            leading_space: 0.,
            byte_range: byte_range.clone(),
            format: style.format(1., color, group),
        });
    }
    let cap = sentez_dom::gui::text_size_cap();
    let set_size = |job: &mut LayoutJob, size: f32| {
        for (section, (_, style)) in job.sections.iter_mut().zip(&runs.spans) {
            section.format = style.format(size, color, group);
        }
    };
    let size = if let Some(key) = key {
        f32::from(cached_size(ctx, key, || {
            ctx.fonts(|fonts| {
                let (mut low, mut high) = (1, cap);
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
        size.clamp(1., f32::from(cap))
    };
    set_size(&mut job, size);
    let galley = ctx.fonts(|fonts| fonts.layout_job(job));
    Some(Layout {
        galley,
        bold,
        vertical,
        color: group.apply(color),
        placeholder,
    })
}

/// Refresh script-visible properties after layout, without publishing placeholder hints.
pub fn publish_text(ctx: &egui::Context, dm: &mut DataModel, elements: &[Element]) {
    for e in elements {
        let id = e.id;
        if !is_text(dm, id) {
            continue;
        }
        let bounds = egui::vec2(e.rect.max.x - e.rect.min.x, e.rect.max.y - e.rect.min.y);
        let layout = measure(ctx, dm, id, bounds, Tint::WHITE).filter(|l| !l.placeholder);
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

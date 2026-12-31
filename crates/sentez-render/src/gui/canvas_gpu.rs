//! Paint contiguous CanvasGroup subtrees into reusable egui-wgpu targets.
use super::*;
use egui::{Context, Id, LayerId, Order, TextureId};
use egui_wgpu::RenderState;
use std::sync::{Arc, LazyLock, Mutex};

mod target;
#[cfg(test)]
mod tests;
use target::Target;

#[derive(serde::Deserialize)]
struct Limits {
    max_pixels: u64,
    max_layers: usize,
    max_depth: usize,
}
static LIMITS: LazyLock<Limits> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/engine/canvas_gpu.toml"
    ))
    .expect("canvas limits")
});

struct Pool {
    state: RenderState,
    pass: u64,
    targets: Vec<Target>,
    used: usize,
    pixels: u64,
}

type SharedPool = Arc<Mutex<Pool>>;

fn key() -> Id {
    Id::new("canvas-targets")
}

/// Bind the current native viewport and retire targets no longer used by its GUI.
pub fn begin_frame(ctx: &Context, state: &RenderState) {
    let pass = ctx.cumulative_pass_nr();
    let pool = ctx.data_mut(|data| {
        data.get_temp_mut_or_insert_with(key(), || {
            Arc::new(Mutex::new(Pool {
                state: state.clone(),
                pass,
                targets: Vec::new(),
                used: 0,
                pixels: 0,
            }))
        })
        .clone()
    });
    let mut pool = pool.lock().unwrap();
    if !Arc::ptr_eq(&pool.state.renderer, &state.renderer) {
        pool.targets.clear();
        pool.state = state.clone();
        pool.used = 0;
        pool.pixels = 0;
    }
    if pool.pass != pass {
        let used = pool.used;
        pool.targets.truncate(used);
        pool.used = 0;
        pool.pixels = 0;
        pool.pass = pass;
    }
}

pub(super) fn paint(
    painter: &Painter,
    origin: egui::Vec2,
    dm: &DataModel,
    batch: &[Element],
    editing: Option<InstanceId>,
) -> bool {
    let ctx = painter.ctx();
    let Some(pool) = ctx.data(|data| data.get_temp::<SharedPool>(key())) else {
        return false;
    };
    let mut pool = pool.lock().unwrap();
    if pool.pass != ctx.cumulative_pass_nr() {
        return false;
    }
    let scene = Scene { dm, editing };
    scene.group(&mut pool, painter, origin, batch, 0).is_some()
}

struct Scene<'a> {
    dm: &'a DataModel,
    editing: Option<InstanceId>,
}

impl Scene<'_> {
    fn group(
        &self,
        pool: &mut Pool,
        parent: &Painter,
        origin: egui::Vec2,
        batch: &[Element],
        depth: usize,
    ) -> Option<()> {
        let root = batch.first()?;
        if depth >= LIMITS.max_depth || root.groups.as_deref()?.get(depth) != Some(&root.id) {
            return None;
        }
        let tint = Tint::group(self.dm, root.id);
        let bounds = screen_rect(root.rect, origin)
            .intersect(screen_rect(root.clip, origin))
            .intersect(parent.clip_rect());
        if tint.invisible() || !bounds.is_positive() {
            return Some(());
        }
        let ctx = parent.ctx();
        let ppp = ctx.pixels_per_point();
        let min = (bounds.min.to_vec2() * ppp).floor() / ppp;
        let size = ((bounds.max.to_vec2() - min) * ppp).ceil();
        let dimensions = [size.x as u32, size.y as u32];
        let slot = pool.reserve(dimensions)?;
        let layer = LayerId::new(Order::Middle, key().with(depth));
        let painter = Painter::new(ctx.clone(), layer, bounds.translate(-min));
        let result = self.children(pool, &painter, origin - min, batch, depth);
        // Always remove the private layer, including when a child needs the fallback path.
        let list = ctx.graphics_mut(|layers| std::mem::take(layers.entry(layer)));
        result?;
        let shapes = list.all_entries().cloned().collect();
        let jobs = ctx.tessellate(shapes, ppp);
        let target = &pool.targets[slot];
        target.render(ctx, &pool.state, &jobs, ppp)?;
        let rect = Rect::from_min_size(min.to_pos2(), size / ppp);
        parent.with_clip_rect(bounds).image(
            target.id,
            rect,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            tint.apply(Color32::WHITE),
        );
        Some(())
    }

    fn children(
        &self,
        pool: &mut Pool,
        painter: &Painter,
        origin: egui::Vec2,
        mut batch: &[Element],
        depth: usize,
    ) -> Option<()> {
        let mut bars = Vec::new();
        while let Some(e) = batch.first() {
            if let Some(&id) = e.groups.as_deref()?.get(depth + 1) {
                let count = batch
                    .iter()
                    .take_while(|item| {
                        item.groups.as_deref().and_then(|path| path.get(depth + 1)) == Some(&id)
                    })
                    .count();
                self.group(pool, painter, origin, &batch[..count], depth + 1)?;
                batch = &batch[count..];
            } else {
                element(painter, origin, self.dm, e, self.editing, Tint::WHITE);
                if e.scroll.is_some() {
                    bars.push(e);
                }
                batch = &batch[1..];
            }
        }
        for e in bars {
            let clip = screen_rect(e.clip, origin);
            scroll_bars(
                &painter.with_clip_rect(clip),
                self.dm,
                e,
                screen_rect(e.rect, origin),
                Tint::WHITE,
            );
        }
        Some(())
    }
}

impl Pool {
    fn reserve(&mut self, size: [u32; 2]) -> Option<usize> {
        let max = self.state.device.limits().max_texture_dimension_2d;
        if self.used >= LIMITS.max_layers || size.iter().any(|&n| n == 0 || n > max) {
            return None;
        }
        let pixels = u64::from(size[0]) * u64::from(size[1]);
        if self.pixels + pixels > LIMITS.max_pixels {
            return None;
        }
        let index = self.used;
        if index == self.targets.len() {
            self.targets.push(Target::new(&self.state, size));
        } else if self.targets[index].size != size {
            self.targets[index] = Target::new(&self.state, size);
        }
        self.used += 1;
        self.pixels += pixels;
        Some(index)
    }
}

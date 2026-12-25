//! Look and feel shared by every widget: palette, fonts, icons.

mod fonts;
pub mod icons;
mod theme;
pub mod widgets;

pub use theme::{dock_style, rgb};

pub fn install(ctx: &egui::Context) {
    fonts::install(ctx);
    theme::apply(ctx);
}

// egui-wgpu 0.29 frees textures before submitting the current draw commands.
pub fn retain_texture(ctx: &egui::Context, texture: &egui::TextureHandle) {
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Vec<egui::TextureHandle>>(egui::Id::NULL)
            .push(texture.clone())
    });
}

pub fn begin_frame(ctx: &egui::Context) {
    if ctx.output(|o| o.num_completed_passes) == 0 {
        ctx.data_mut(|d| d.remove::<Vec<egui::TextureHandle>>(egui::Id::NULL));
    }
}

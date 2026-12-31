//! Each layer is submitted before the shared egui renderer reuses its vertex buffers.
use super::*;
use egui::epaint::Primitive;
use egui_wgpu::ScreenDescriptor;

pub(super) struct Target {
    pub size: [u32; 2],
    pub id: TextureId,
    view: wgpu::TextureView,
    renderer: Arc<egui::mutex::RwLock<egui_wgpu::Renderer>>,
    #[cfg(test)]
    pub texture: wgpu::Texture,
}

impl Drop for Target {
    fn drop(&mut self) {
        self.renderer.write().free_texture(&self.id);
    }
}

impl Target {
    pub fn new(state: &RenderState, size: [u32; 2]) -> Self {
        let texture = state.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("canvas-group"),
            size: wgpu::Extent3d {
                width: size[0],
                height: size[1],
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: state.target_format,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT
                | wgpu::TextureUsages::TEXTURE_BINDING
                | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = texture.create_view(&Default::default());
        let id = state.renderer.write().register_native_texture(
            &state.device,
            &view,
            wgpu::FilterMode::Linear,
        );
        Self {
            size,
            id,
            view,
            renderer: state.renderer.clone(),
            #[cfg(test)]
            texture,
        }
    }

    pub fn render(
        &self,
        ctx: &Context,
        state: &RenderState,
        jobs: &[egui::ClippedPrimitive],
        ppp: f32,
    ) -> Option<()> {
        let device = &state.device;
        let queue = &state.queue;
        let screen = ScreenDescriptor {
            size_in_pixels: self.size,
            pixels_per_point: ppp,
        };
        let mut renderer = self.renderer.write();
        // New glyphs must be visible before eframe uploads the rest of this pass.
        let atlas = TextureId::default();
        if let Some(delta) = ctx.fonts(|fonts| fonts.font_image_delta()) {
            ctx.tex_manager().write().set(atlas, delta.clone());
            if delta.pos.is_none() || renderer.texture(&atlas).is_some() {
                renderer.update_texture(device, queue, atlas, &delta);
            }
        }
        if renderer.texture(&atlas).is_none() {
            let image = ctx.fonts(|fonts| fonts.image());
            let delta = egui::epaint::ImageDelta::full(image, egui::TextureOptions::LINEAR);
            renderer.update_texture(device, queue, atlas, &delta);
        }
        for job in jobs {
            let Primitive::Mesh(mesh) = &job.primitive else {
                return None;
            };
            if renderer.texture(&mesh.texture_id).is_none() {
                // Newly decoded images reach eframe at the end of the current pass.
                ctx.request_repaint();
                return None;
            }
        }
        let mut encoder = device.create_command_encoder(&Default::default());
        let commands = renderer.update_buffers(device, queue, &mut encoder, jobs, &screen);
        {
            let mut pass = encoder
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    label: Some("canvas-group"),
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &self.view,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    depth_stencil_attachment: None,
                    timestamp_writes: None,
                    occlusion_query_set: None,
                })
                .forget_lifetime();
            renderer.render(&mut pass, jobs, &screen);
        }
        queue.submit(commands.into_iter().chain([encoder.finish()]));
        Some(())
    }
}

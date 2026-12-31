use eframe::{egui_wgpu::RenderState, wgpu::FilterMode};
use egui::{Color32, Painter, Rect, TextureId};
use sentez_render::{
    gpu::{max_msaa, GpuRenderer},
    Camera, Scene,
};

pub(super) struct Viewport {
    state: RenderState,
    renderer: GpuRenderer,
    binding: Option<(TextureId, u64)>,
}

impl Viewport {
    pub fn new(state: RenderState) -> Self {
        let renderer = GpuRenderer::with_default_quality(
            state.device.clone(),
            state.queue.clone(),
            max_msaa(&state.adapter),
        );
        Self {
            state,
            renderer,
            binding: None,
        }
    }

    pub fn paint(&mut self, painter: &Painter, rect: Rect, scene: &Scene, camera: &Camera) {
        sentez_render::gui::begin_canvas_frame(painter.ctx(), &self.state);
        let size = rect.size() * painter.ctx().pixels_per_point();
        if !rect.is_positive() {
            return;
        }
        self.renderer.render(
            scene,
            camera,
            (size.x.round() as u32).max(1),
            (size.y.round() as u32).max(1),
        );
        let generation = self.renderer.generation();
        if self.binding.is_none_or(|(_, old)| old != generation) {
            let Some(view) = self.renderer.output_view() else {
                return;
            };
            let mut ui = self.state.renderer.write();
            let device = &self.state.device;
            let id = if let Some((id, _)) = self.binding {
                ui.update_egui_texture_from_wgpu_texture(device, view, FilterMode::Linear, id);
                id
            } else {
                ui.register_native_texture(device, view, FilterMode::Linear)
            };
            self.binding = Some((id, generation));
        }
        if let Some((id, _)) = self.binding {
            painter.image(
                id,
                rect,
                Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
    }
}

impl Drop for Viewport {
    fn drop(&mut self) {
        if let Some((id, _)) = self.binding {
            self.state.renderer.write().free_texture(&id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::{egui_wgpu, wgpu};
    use std::sync::Arc;

    #[test]
    fn native_frames_keep_one_registered_image_across_resizes() {
        let instance = wgpu::Instance::default();
        let Some(adapter) = pollster::block_on(instance.request_adapter(&Default::default()))
        else {
            assert!(std::env::var_os("SENTEZ_REQUIRE_GPU").is_none());
            return;
        };
        let descriptor = (egui_wgpu::WgpuConfiguration::default().device_descriptor)(&adapter);
        let (device, queue) =
            pollster::block_on(adapter.request_device(&descriptor, None)).unwrap();
        let format = wgpu::TextureFormat::Rgba8Unorm;
        let ui = egui_wgpu::Renderer::new(&device, format, None, 1, false);
        let state = RenderState {
            adapter: Arc::new(adapter),
            available_adapters: Arc::from([]),
            device: Arc::new(device),
            queue: Arc::new(queue),
            target_format: format,
            renderer: Arc::new(egui::mutex::RwLock::new(ui)),
        };
        let mut player = crate::Player::new(crate::tests::game_with(
            sentez_luau::Budget::configured().unwrap(),
        ));
        player
            .game
            .runtime
            .run_source(
                "local p=Instance.new('Part',workspace); p.Anchored=true",
                "scene",
                None,
            )
            .unwrap();
        player.viewport = Some(Viewport::new(state.clone()));
        let ctx = egui::Context::default();
        let mut previous = None;
        for width in [160, 240, 240] {
            let out = ctx.run(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(width as f32, 120.),
                    )),
                    ..Default::default()
                },
                |ctx| player.frame(ctx),
            );
            let viewport = player.viewport.as_ref().unwrap();
            let (id, _) = viewport.binding.unwrap();
            assert_eq!(previous.get_or_insert(id), &id);
            assert!(out
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, egui::Shape::Mesh(m) if m.texture_id == id)));
            assert!(state.renderer.read().texture(&id).is_some());
            assert_eq!(viewport.renderer.output_texture().unwrap().width(), width);
            assert!(viewport.renderer.stats().instances > 0);
        }
        drop(player);
        assert!(state.renderer.read().texture(&previous.unwrap()).is_none());
    }
}

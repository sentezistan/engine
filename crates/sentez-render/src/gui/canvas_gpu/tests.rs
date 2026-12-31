use super::*;
use sentez_types::{Color3, UDim2};

fn pixel(state: &RenderState, target: &Target) -> [u8; 4] {
    let buffer = state.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 4,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = state.device.create_command_encoder(&Default::default());
    let mut source = target.texture.as_image_copy();
    source.origin = wgpu::Origin3d { x: 16, y: 16, z: 0 };
    encoder.copy_texture_to_buffer(
        source,
        wgpu::ImageCopyBuffer {
            buffer: &buffer,
            layout: Default::default(),
        },
        wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        },
    );
    state.queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(wgpu::MapMode::Read, |result| result.unwrap());
    state.device.poll(wgpu::Maintain::Wait);
    let bytes = slice.get_mapped_range();
    bytes[..].try_into().unwrap()
}

#[test]
fn nested_panels_fade_once_and_reuse_targets() {
    let instance = wgpu::Instance::default();
    let Some(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        assert!(std::env::var_os("SENTEZ_REQUIRE_GPU").is_none());
        return;
    };
    let descriptor = (egui_wgpu::WgpuConfiguration::default().device_descriptor)(&adapter);
    let (device, queue) = pollster::block_on(adapter.request_device(&descriptor, None)).unwrap();
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let renderer = egui_wgpu::Renderer::new(&device, format, None, 1, false);
    let state = RenderState {
        adapter: Arc::new(adapter),
        available_adapters: Arc::from([]),
        device: Arc::new(device),
        queue: Arc::new(queue),
        target_format: format,
        renderer: Arc::new(egui::mutex::RwLock::new(renderer)),
    };
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let starter = dm.get_service(names::StarterGui).unwrap();
    let screen = dm.create(names::ScreenGui).unwrap();
    dm.set_parent(screen, Some(starter)).unwrap();
    let mut add = |class: &str, parent, color: Color3, alpha: f64| {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(parent)).unwrap();
        dm.set_property(id, names::Size, Variant::UDim2(UDim2::new(0., 64, 0., 64)))
            .unwrap();
        dm.set_property(id, names::BackgroundColor3, Variant::Color3(color))
            .unwrap();
        dm.set_property(id, names::BackgroundTransparency, Variant::Float(alpha))
            .unwrap();
        id
    };
    let outer = add(names::CanvasGroup, screen, Color3::default(), 1.);
    let inner = add(names::CanvasGroup, outer, Color3::default(), 1.);
    add(names::Frame, inner, Color3::new(1., 0., 0.), 0.);
    add(names::Frame, inner, Color3::new(0., 1., 0.), 0.);
    let label = add(names::TextLabel, inner, Color3::default(), 1.);
    dm.set_property(label, names::Text, Variant::String("X".into()))
        .unwrap();
    dm.set_property(label, names::TextSize, Variant::Float(8.))
        .unwrap();
    let ctx = Context::default();
    let mut previous = None;
    for (fade, expected) in [(0.5, 128u8), (0., 255)] {
        dm.set_property(inner, names::GroupTransparency, Variant::Float(fade))
            .unwrap();
        let output = ctx.run(Default::default(), |ctx| {
            begin_frame(ctx, &state);
            let painter = ctx.layer_painter(LayerId::background());
            super::super::paint(
                &painter,
                Rect::from_min_size(egui::pos2(30., 20.), egui::vec2(100., 100.)),
                &dm,
                false,
            );
        });
        let pool = ctx.data(|d| d.get_temp::<SharedPool>(key())).unwrap();
        let pool = pool.lock().unwrap();
        assert_eq!(pool.used, 2);
        let target = &pool.targets[0];
        assert_eq!(*previous.get_or_insert(target.id), target.id);
        assert!(output
            .shapes
            .iter()
            .any(|s| matches!(&s.shape,egui::Shape::Mesh(m) if m.texture_id==target.id)));
        let [r, g, b, a] = pixel(&state, target);
        assert_eq!([r, b], [0, 0]);
        assert!(
            g.abs_diff(expected) <= 1 && a.abs_diff(expected) <= 1,
            "{g} {a}"
        );
    }
    drop(ctx);
    assert!(state.renderer.read().texture(&previous.unwrap()).is_none());
}

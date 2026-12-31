//! The 3D view: Studio-style camera, selection, transform gizmos, drawn through `sentez-render`.

mod camera_input;
pub(crate) mod camera_sync;
mod context_menu;
mod frame_graph;
mod gui_edit;
mod marquee;
mod outline;
#[cfg(test)]
mod parity_tests;
mod selectable;
mod stats_overlay;
mod transform_tool;
mod view_cube;

use crate::gizmo::View;
use crate::gpu_viewport::GpuViewport;
use crate::perf::Perf;
use crate::scene_texture::SceneTexture;
use crate::scene_update::SceneCache;
use crate::session::EditorSession;
use camera_sync::CameraSync;
use egui::Sense;
use sentez_render::{camera::Camera, pick::pick};
use sentez_types::glam::Vec2;
use transform_tool::TransformTool;

#[derive(Default)]
pub struct Viewport {
    pub flag: Option<&'static str>,
    pub grid: bool,
    pub joint_details: bool,
    pub depth_joints: bool,
    pub(crate) joint_picker: Option<String>,
    pub(crate) picked_joint: Option<sentez_types::InstanceId>,
    pub hide_selector: bool,
    pub camera: Camera,
    gui: gui_edit::Editor,
    scene_texture: SceneTexture,
    scene_cache: SceneCache,
    gpu: Option<GpuViewport>,
    tool: TransformTool,
    marquee: marquee::Marquee,
    view_cube: view_cube::ViewCube,
    camera_sync: CameraSync,
    game_view: Camera,
    pub(super) controls: camera_input::Controls,
    pub perf: Perf,
    pub(super) graph: frame_graph::Graph,
}

impl Viewport {
    pub(crate) fn cancel_transform(&mut self) {
        self.tool = TransformTool::default();
        self.marquee = Default::default();
    }

    pub fn apply_render_settings(&mut self, settings: &crate::settings::RenderSettings) {
        if let Some(gpu) = &mut self.gpu {
            gpu.apply(settings);
        }
    }

    pub fn gpu_mut(&mut self) -> Option<&mut GpuViewport> {
        self.gpu.as_mut()
    }

    pub fn attach_gpu(&mut self, state: egui_wgpu::RenderState) {
        let gpu = GpuViewport::new(state);
        self.perf.adapter = Some(gpu.report().clone());
        self.gpu = Some(gpu);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, s: &mut EditorSession) {
        let (resp, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
        let rect = resp.rect;
        let playing = s.is_playing();
        let client = s
            .play
            .as_ref()
            .filter(|play| play.runtime.mode() == sentez_luau::RunMode::Play);
        let extract_started = std::time::Instant::now();
        self.scene_cache
            .project(s.documents.epoch, s.path.as_deref());
        if self.scene_cache.refresh_live(&s.dm.borrow(), ui.ctx()) {
            self.perf
                .extract
                .push(extract_started.elapsed().as_secs_f32() * 1000.0);
        }
        let scene = self.scene_cache.scene();
        let selector = (!playing && !self.hide_selector).then(|| {
            ui.interact(
                view_cube::interaction_area(rect, &self.camera, ui.input(|i| i.has_touch_screen())),
                resp.id.with("selector"),
                Sense::click_and_drag(),
            )
        });
        sentez_render::gui::set_assets(ui.ctx(), self.scene_cache.assets());
        let motion = self.controls.pointer(ui, &resp, s, client.is_some());
        let mut screen = client.filter(|p| !p.paused).map(|play| {
            sentez_runtime::play::input::update_with_tool(
                ui,
                &resp,
                &play.runtime,
                motion.0,
                s.tool != crate::gizmo::Tool::None,
            )
        });
        let game_view = client.is_some();
        if game_view {
            if let Some(cam) = sentez_runtime::play::camera::game_camera(&s.dm.borrow()) {
                self.game_view = cam;
            }
        } else {
            self.controls
                .update(ui, &resp, &mut self.camera, s, scene, motion);
            self.view_cube
                .animate(&mut self.camera, ui.input(|i| i.time));
            self.camera_sync
                .sync(&mut s.dm.borrow_mut(), &mut self.camera);
        }
        let camera = if game_view {
            self.game_view.clone()
        } else {
            self.camera.clone()
        };

        let view = View {
            camera: &camera,
            rect,
        };
        let over_cube = !playing
            && !self.hide_selector
            && ui.input(|i| {
                let p = &i.pointer;
                p.press_origin()
                    .or(p.interact_pos())
                    .is_some_and(|p| selector.as_ref().is_some_and(|r| r.rect.contains(p)))
            });
        let gui = self.gui.update_blocked(&resp, s, over_cube);
        let has_tool = s.tool != crate::gizmo::Tool::None;
        let world = has_tool && !gui.consumed && self.flag.is_none() && !over_cube;
        let mut marker_pressed = false;
        if world && !playing {
            self.tool.markers.refresh(
                s,
                self.joint_details || self.joint_picker.is_some(),
                self.scene_cache.view().key,
            );
            self.tool.markers.occlusion(
                &view,
                scene,
                !self.depth_joints || self.joint_picker.is_some(),
            );
            marker_pressed = ui
                .input(|i| i.pointer.press_origin())
                .is_some_and(|p| self.tool.markers.pick(view.ray(p)).is_some());
        }
        self.marquee.update(
            &resp,
            s,
            &view,
            world && !marker_pressed && self.joint_picker.is_none(),
            &scene.skinned,
            &self.tool.markers,
        );
        let selected = self
            .marquee
            .preview
            .as_ref()
            .map_or(&s.selection, |(_, ids)| ids);
        self.perf.parts = scene.parts.len();
        self.perf.playing = playing;
        self.perf.selected = selected.len();
        self.perf.gpu_path = self.gpu.is_some();
        let plan = outline::Plan::new(&s.dm.borrow(), selected);
        let outline = !plan.ids.is_empty();
        match &mut self.gpu {
            Some(gpu) => gpu.paint(&painter, rect, &self.scene_cache.view(), &camera, &plan.ids),
            None => self
                .scene_texture
                .paint(&painter, rect, &self.scene_cache.view(), &camera),
        }
        if self.grid && !playing {
            grid(
                &camera,
                rect,
                &painter,
                s.snap.move_step,
                ui.visuals().weak_text_color(),
            );
        }
        if self.flag.is_some() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.flag = None;
        }
        if let Some(prop) = self.flag {
            painter.text(
                rect.left_top(),
                egui::Align2::LEFT_TOP,
                sentez_types::text::fill("studio_viewport.esc", &[&prop]),
                egui::FontId::default(),
                ui.visuals().strong_text_color(),
            );
        }
        let hover = resp
            .hover_pos()
            .filter(|_| {
                has_tool
                    && !playing
                    && !over_cube
                    && !gui.hover
                    && !ui.input(|i| i.pointer.any_down())
            })
            .and_then(|p| pick(scene, view.ray(p)))
            .map(|(id, _)| id)
            .filter(|&id| !selectable::locked(&s.dm.borrow(), id));
        plan.paint(&painter, &view, scene, hover);
        if world && !playing {
            self.tool.markers.paint(&painter, &view);
        }
        if let Some(class) = &self.joint_picker {
            if world && !playing && resp.clicked_by(egui::PointerButton::Primary) {
                self.picked_joint = resp
                    .interact_pointer_pos()
                    .and_then(|p| self.tool.markers.pick(view.ray(p)))
                    .filter(|&id| s.dm.borrow().is_a(id, class));
            }
        }
        let over_gizmo = self.joint_picker.is_some()
            || self.marquee.preview.is_none()
                && world
                && self.tool.show(ui, &resp, &painter, &view, s, scene);

        self.marquee.paint(&painter);
        // Edit shows `StarterGui`, a Play client its own `PlayerGui`; a server run has no screen.
        if let Some(screen) = &mut screen {
            if let Some(play) = &s.play {
                screen.consumed |=
                    self.gui
                        .play_text
                        .show(ui, &resp, &play.runtime, &screen.elements, &painter);
                screen.paint_interactions(&painter);
            }
        } else if !playing {
            gui.paint(&painter, rect, s);
            self.gui.show_inline(ui, s, rect, &gui);
            if crate::config::viewport_metrics().gui_bar.visible {
                self.gui.toolbar(ui, s, rect, &gui);
            }
        } else if game_view {
            sentez_render::gui::paint(&painter, rect, &s.dm.borrow(), playing);
        }
        if resp.clicked_by(egui::PointerButton::Primary)
            && has_tool
            && !gui.consumed
            && !over_gizmo
            && !over_cube
            && !screen.is_some_and(|s| s.consumed)
        {
            if let Some(p) = resp.interact_pointer_pos() {
                let size = Vec2::new(rect.width().max(1.0), rect.height().max(1.0));
                let local = p - rect.min;
                let ray = camera.ray(Vec2::new(local.x, local.y), size);
                let (additive, single) =
                    ui.input(|i| (i.modifiers.command || i.modifiers.shift, i.modifiers.alt));
                let hit = selectable::pick(&s.dm.borrow(), &scene.skinned, ray).map(|(part, _)| {
                    if single || self.flag.is_some() {
                        part
                    } else {
                        selectable::owner(&s.dm.borrow(), part)
                    }
                });
                match hit {
                    Some(id) => {
                        s.select(id, additive && self.flag.is_none());
                        if let Some(prop) = self.flag.filter(|_| !playing) {
                            s.toggle_flag_on_selection(prop);
                        }
                    }
                    None if !additive => s.clear_selection(),
                    None => {}
                }
            }
        }
        if !playing
            && !over_cube
            && !gui.consumed
            && !over_gizmo
            && !(resp.secondary_clicked() && self.controls.turned_with_secondary)
        {
            context_menu::show(&resp, s, &view, scene);
        }
        if let Some(selector) = selector {
            self.view_cube.show(
                ui,
                &painter,
                rect,
                &self.camera,
                &selector,
                self.controls.orbit_distance(),
            );
        }
        if let Some(gpu) = &self.gpu {
            let stats = gpu.frame_stats().clone();
            self.perf.shadow_cached = stats.shadow_cached;
            self.perf.cull = stats.cull;
            self.perf.render = Some(stats);
        }
        self.perf.outline = outline;
        self.graph.paint(&painter, rect);
        if self.perf.show {
            stats_overlay::paint(&painter, rect, &self.perf);
        }
    }
}
fn grid(cam: &Camera, r: egui::Rect, p: &egui::Painter, step: f32, color: egui::Color32) {
    use sentez_types::glam::Vec3;
    if !step.is_finite() || step <= 0. {
        return;
    }
    let size = Vec2::new(r.width(), r.height());
    let center = (cam.eye / step).round() * step;
    let origin = Vec3::new(center.x, 0., center.z);
    #[derive(serde::Deserialize)]
    struct Grid {
        extent: i32,
        stroke: f32,
        opacity: f32,
    }
    static STYLE: std::sync::LazyLock<Grid> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!("../../../../data/theme/grid.toml")).unwrap()
    });
    let extent = STYLE.extent;
    for axis in [Vec3::X, Vec3::Z] {
        let across = Vec3::ONE - Vec3::Y - axis;
        for j in -extent..=extent {
            let a = origin + axis * j as f32 * step;
            let mut last = None;
            for i in -extent..=extent {
                let point = cam
                    .world_to_screen(a + across * i as f32 * step, size)
                    .map(|v| r.min + egui::vec2(v.x, v.y));
                if let (Some(u), Some(v)) = (last, point) {
                    p.line_segment(
                        [u, v],
                        egui::Stroke::new(STYLE.stroke, color.gamma_multiply(STYLE.opacity)),
                    );
                }
                last = point;
            }
        }
    }
}

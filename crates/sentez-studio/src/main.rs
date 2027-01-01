//! Sentez Engine entry point.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod actions;
mod app;
mod bench;
mod chrome;
mod cli;
mod command_bar;
mod config;
mod dialogs;
mod dock;
mod gizmo;
mod gpu_recovery;
mod gpu_setup;
mod gpu_viewport;
mod panels;
mod parenting;
mod perf;
mod project_folder;
mod project_settings;
mod scene_texture;
mod scene_update;
mod script_editor;
mod script_links;
mod session;
mod session_flags;
mod settings;
mod settings_ui;
mod shortcuts;
mod snapshot;
mod studio_settings;
mod template_picker;
mod tree_ops;
mod ui;
mod units;
mod viewport;

use sentez_player::diagnostics;

fn main() -> eframe::Result<()> {
    diagnostics::attach_parent_console();
    diagnostics::install(config::editor_defaults().window_title.clone());
    // An exported game is this same executable with a place appended: run it as the player.
    let packed = std::env::current_exe()
        .ok()
        .and_then(|e| sentez_project::pack::read_payload(&e).ok().flatten())
        .is_some();
    if packed {
        return sentez_player::run();
    }
    if std::env::args().nth(1).as_deref() == Some("bench") {
        if let Err(e) = bench::run(std::env::args().skip(2)) {
            diagnostics::record(&format!("sentez-studio bench: {e}"));
            std::process::exit(2);
        }
        return Ok(());
    }
    let args = match cli::parse(std::env::args().skip(1)) {
        Ok(a) => a,
        Err(e) => {
            diagnostics::fatal(
                &config::editor_defaults().window_title,
                &format!("sentez-studio: {e}"),
            );
            std::process::exit(2);
        }
    };
    if args.screenshot.is_some() {
        if let Err(e) = snapshot::run(&args) {
            diagnostics::record(&format!("sentez-studio: {e}"));
            std::process::exit(1);
        }
        return Ok(());
    }
    let mut window = egui::ViewportBuilder::default()
        .with_inner_size(config::theme().metrics.main_size)
        .with_min_inner_size(config::theme().metrics.main_min)
        .with_title(crate::config::editor_defaults().window_title.as_str())
        .with_decorations(!studio_settings::Preferences::saved().custom_frame());
    if let Some(icon) = sentez_project::brand::window_icon() {
        window = window.with_icon(egui::IconData {
            rgba: icon.rgba,
            width: icon.width,
            height: icon.height,
        });
    }
    let safe = gpu_recovery::safe();
    let mut settings = settings::RenderSettings::load();
    gpu_recovery::track(args.open.as_deref());
    if safe {
        settings.vsync = true;
        settings.backend = "Auto".into();
    } else {
        gpu_recovery::install();
    }
    let options = eframe::NativeOptions {
        viewport: window,
        renderer: eframe::Renderer::Wgpu,
        wgpu_options: gpu_setup::configuration(&settings),
        depth_buffer: 0,
        multisampling: 0,
        ..Default::default()
    };
    let open = args.open.clone();
    let started = eframe::run_native(
        crate::config::editor_defaults().window_title.as_str(),
        options,
        Box::new(move |cc| {
            ui::install(&cc.egui_ctx);
            let mut app = app::StudioApp::launch(open.clone()).with_persistent_layout();
            if safe {
                let warning = sentez_types::text::get("studio_gpu.safe_viewport");
                diagnostics::record(warning);
                app.session.log.push(sentez_luau::LogKind::Warning, warning, 0.0);
                rfd::MessageDialog::new()
                    .set_title(&config::editor_defaults().window_title)
                    .set_description(warning)
                    .set_level(rfd::MessageLevel::Warning)
                    .show();
            } else if let Some(state) = cc.wgpu_render_state.clone() {
                gpu_recovery::watch(&state.device, cc.egui_ctx.clone());
                app.attach_gpu(state);
            }
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = &started {
        diagnostics::fatal(
            &config::editor_defaults().window_title,
            &format!("sentez-studio: {e}"),
        );
    }
    started
}

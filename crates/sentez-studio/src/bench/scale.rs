//! Ignored timing probes on a large place:
//! `cargo test -p sentez-studio --release --bins scale -- --ignored --nocapture --test-threads=1`.
//! `SENTEZ_SCALE_PARTS` overrides the Part count.

use crate::{panels::Panels, session::EditorSession};
use sentez_dom::DataModel;
use sentez_types::{CFrame, Variant, Vector3};
use std::time::Instant;

fn parts() -> usize {
    std::env::var("SENTEZ_SCALE_PARTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or_else(|| super::Options::default().sizes[1])
}

fn report(name: &str, since: Instant) {
    println!("scale {name} ms {:.3}", super::ms(since));
}

fn workspace_parts(dm: &DataModel) -> Vec<sentez_types::InstanceId> {
    let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
    dm.children(ws).to_vec()
}

#[test]
#[ignore = "manual 10k Part timing"]
fn scale_save_load_undo() {
    let t = Instant::now();
    let dm = super::scene::build(parts());
    report("build", t);
    let ids = workspace_parts(&dm);
    let path = std::env::temp_dir().join(format!("sentez-scale-{}", std::process::id()));
    let t = Instant::now();
    sentez_project::place::save(&dm, &path).unwrap();
    report("save", t);
    println!(
        "scale file_bytes {}",
        std::fs::metadata(&path).unwrap().len()
    );
    let t = Instant::now();
    let (loaded, warnings) =
        sentez_project::place::load(sentez_reflection::embedded(), &path).unwrap();
    report("load", t);
    assert!(warnings.is_empty());
    assert_eq!(workspace_parts(&loaded).len(), ids.len());
    std::fs::remove_file(&path).ok();
    let mut s = EditorSession::with_model(loaded, None);
    let ids = workspace_parts(&s.dm.borrow());
    let t = Instant::now();
    s.edit("Move all", None, |dm| {
        for (i, id) in ids.iter().enumerate() {
            let at = Vector3::new(i as f32, 0.0, 0.0);
            dm.set_property(*id, "CFrame", Variant::CFrame(CFrame::from_position(at)))
                .unwrap();
        }
    });
    report("edit_all", t);
    let t = Instant::now();
    s.undo();
    report("undo", t);
    let t = Instant::now();
    s.redo();
    report("redo", t);
}

#[test]
#[ignore = "manual 10k Part timing"]
fn scale_play_cycle() {
    let dm = super::scene::build(parts());
    let ids = workspace_parts(&dm);
    let mut s = EditorSession::with_model(dm, None);
    let t = Instant::now();
    s.play();
    report("play_start", t);
    assert!(s.is_playing());
    let t = Instant::now();
    for _ in 0..30 {
        s.tick(1.0 / 60.0);
    }
    println!("scale play_tick_idle ms {:.3}", super::ms(t) / 30.0);
    let runtime = &s.play.as_ref().unwrap().runtime;
    let source = format!(
        "local ids = workspace:GetChildren() \
         local i = 0 \
         game:GetService('RunService').Heartbeat:Connect(function() \
           i = (i % {n}) + 1 \
           ids[i].Position = ids[i].Position + Vector3.new(0, 0.01, 0) \
         end)",
        n = ids.len()
    );
    runtime.run_source(&source, "scale", None).ok();
    let t = Instant::now();
    for _ in 0..30 {
        s.tick(1.0 / 60.0);
    }
    println!(
        "scale play_tick_script_moves_one ms {:.3}",
        super::ms(t) / 30.0
    );
    let t = Instant::now();
    s.stop();
    report("play_stop", t);
    assert!(!s.is_playing());
}

#[test]
#[ignore = "manual 10k Part timing"]
fn scale_physics_and_luau_step() {
    let mut dm = super::scene::build(parts());
    let (sync, step) = super::physics(&mut dm, 20);
    println!("scale physics_first_sync ms {sync:.3}");
    println!("scale physics_step_mean ms {step:.3}");
    let shared = std::rc::Rc::new(std::cell::RefCell::new(dm));
    let rt = sentez_luau::LuauRuntime::new(
        shared,
        sentez_luau::OutputLog::default(),
        sentez_luau::RunMode::Edit,
    )
    .unwrap();
    rt.run_source(
        "local n = 0 game:GetService('RunService').Heartbeat:Connect(function() n += 1 end)",
        "scale",
        None,
    )
    .ok();
    rt.step(1.0 / 60.0);
    let t = Instant::now();
    for _ in 0..60 {
        rt.step(1.0 / 60.0);
    }
    println!("scale luau_step_idle ms {:.3}", super::ms(t) / 60.0);
}

#[test]
#[ignore = "manual 10k Part timing"]
fn scale_explorer() {
    let dm = super::scene::build(parts());
    let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
    let mut s = EditorSession::with_model(dm, None);
    let mut panels = Panels::default();
    panels.explorer.expand(ws);
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    let mut draw = || {
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(350., 650.),
                )),
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| panels.show("explorer", ui, &mut s));
            },
        );
    };
    let t = Instant::now();
    draw();
    report("explorer_first_draw", t);
    let t = Instant::now();
    for _ in 0..20 {
        draw();
    }
    println!("scale explorer_draw ms {:.3}", super::ms(t) / 20.0);
}

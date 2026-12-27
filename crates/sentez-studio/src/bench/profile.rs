use crate::{panels::Panels, session::EditorSession};
use std::time::Instant;

fn sample(label: &str, count: usize, mut step: impl FnMut()) {
    let mut times = Vec::with_capacity(count);
    for _ in 0..count {
        let start = Instant::now();
        step();
        times.push(super::ms(start));
    }
    println!(
        "{label} ms {:.4} p95 {:.4} n={count}",
        super::mean(&times),
        super::p95(&times)
    );
}

#[test]
fn sampling_runs_exactly_the_requested_steps() {
    let mut steps = 0;
    sample("counter", 3, || steps += 1);
    assert_eq!(steps, 3);
}

#[test]
#[ignore = "manual panel and simulation timing"]
fn studio_profile() {
    let t = Instant::now();
    let a = crate::app::StudioApp::launch(None);
    assert!(a.picker.home);
    println!("Home init ms {:.4}", super::ms(t));
    let dm = super::scene::build(1200);
    let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
    let id = dm
        .find_first_child_of_class(ws, sentez_types::names::Part)
        .unwrap();
    let mut s = EditorSession::with_model(dm, None);
    s.select(id, false);
    let mut panels = Panels::default();
    panels.explorer.expand(ws);
    let ctx = egui::Context::default();
    crate::ui::install(&ctx);
    for panel in ["explorer", "properties"] {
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
                    egui::CentralPanel::default().show(ctx, |ui| panels.show(panel, ui, &mut s));
                },
            );
        };
        draw();
        sample(panel, 100, draw);
    }
    let t = Instant::now();
    s.play();
    assert!(s.is_playing());
    println!("Play startup ms {:.4}", super::ms(t));
    sample("Play tick", 60, || s.tick(1. / 60.));
    s.stop();
}

//! Headless screenshots: runs the real editor UI through egui without a window or GPU and
//! rasterizes the tessellated output on the CPU into a PNG.

mod png_out;
mod raster;
mod setup;
mod textures;

use crate::app::StudioApp;
use crate::cli::Args;
use egui::{Event, PointerButton, Pos2, RawInput, Rect};
pub use raster::Canvas;
use textures::Textures;

pub(crate) fn asset_snapshot(ctx: &egui::Context) -> bool {
    ctx.data(|d| {
        d.get_temp::<bool>(egui::Id::new("asset_snapshot"))
            .unwrap_or_default()
    })
}

fn raw_input(args: &Args, time: f64, events: Vec<Event>) -> RawInput {
    let ppp = args.pixels_per_point;
    let (w, h) = args.size;
    RawInput {
        screen_rect: Some(Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(w as f32 / ppp, h as f32 / ppp),
        )),
        time: Some(time),
        events,
        ..Default::default()
    }
}

fn click_events(at: Pos2, button: PointerButton) -> [Vec<Event>; 3] {
    let press = |pressed| Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Default::default(),
    };
    [
        vec![Event::PointerMoved(at)],
        vec![press(true)],
        vec![press(false)],
    ]
}

/// Renders the editor as configured by `args` and returns the finished canvas.
pub fn render(args: &Args) -> Canvas {
    render_with(args, |_| {})
}
fn render_with(args: &Args, setup: impl FnOnce(&mut StudioApp)) -> Canvas {
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(args.pixels_per_point);
    sentez_render::gui::synchronous_images(&ctx);
    crate::ui::install(&ctx);
    if args.assets {
        ctx.data_mut(|d| d.insert_temp(egui::Id::new("asset_snapshot"), true));
    }
    let mut app = if args.home {
        StudioApp::launch(None)
    } else {
        StudioApp::new(args.open.clone())
    };
    setup::prepare(&mut app, args);
    setup(&mut app);
    if args.assistant {
        app.panels
            .assistant_snapshot(args.assistant_settings, args.assistant_chat, &app.session);
    }
    let mut textures = Textures::default();
    let mut frame = 0usize;
    let mut last = None;
    let mut run_frame = |app: &mut StudioApp, events: Vec<Event>, textures: &mut Textures| {
        let output = ctx.run(
            raw_input(
                args,
                frame as f64 / crate::config::measurement().snapshot_hz,
                events,
            ),
            |ctx| {
                if args.assistant {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| app.panels.show("assistant", ui, &mut app.session));
                } else if args.assets {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| app.panels.show("assets", ui, &mut app.session));
                } else {
                    app.ui(ctx)
                }
            },
        );
        textures.apply(&output.textures_delta);
        frame += 1;
        last = Some((output.shapes, output.pixels_per_point));
    };
    for _ in 0..4 {
        run_frame(&mut app, Vec::new(), &mut textures);
    }
    for (at, button) in [
        (args.click, PointerButton::Primary),
        (args.right_click, PointerButton::Secondary),
    ] {
        let Some(at) = at else { continue };
        for events in click_events(Pos2::from(at), button) {
            run_frame(&mut app, events, &mut textures);
        }
        for _ in 0..3 {
            run_frame(&mut app, Vec::new(), &mut textures);
        }
    }
    if let Some(at) = args.hover {
        run_frame(
            &mut app,
            vec![Event::PointerMoved(at.into())],
            &mut textures,
        );
        for _ in 0..4 {
            run_frame(&mut app, Vec::new(), &mut textures);
        }
    }
    if let Some((from, to)) = args.drag {
        let [moved, press, _] = click_events(Pos2::from(from), PointerButton::Primary);
        for events in [moved, press, vec![Event::PointerMoved(Pos2::from(to))]] {
            run_frame(&mut app, events, &mut textures);
        }
        for _ in 0..3 {
            run_frame(&mut app, Vec::new(), &mut textures);
        }
    }
    let (shapes, ppp) = last.expect("at least one frame ran");
    let primitives = ctx.tessellate(shapes, ppp);
    let mut canvas = Canvas::new(args.size.0 as usize, args.size.1 as usize);
    canvas.draw(&primitives, &textures, ppp);
    canvas
}

pub fn run(args: &Args) -> Result<(), String> {
    let Some(path) = &args.screenshot else {
        return Err("--screenshot needs a path".into());
    };
    let canvas = render(args);
    png_out::write(path, &canvas)?;
    println!(
        "wrote {} ({}x{})",
        path.display(),
        canvas.width,
        canvas.height
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config;
    use crate::ui::rgb;

    fn shot(args: Args) -> Canvas {
        render(&args)
    }

    #[test]
    fn asset_snapshot_finishes_visible_thumbnails_before_capture() {
        let args = Args {
            size: (900, 580),
            assets: true,
            click: Some((240.0, 100.0)),
            ..Args::default()
        };
        let first = render(&args);
        let second = render(&args);
        assert!(first.pixels() == second.pixels());
    }

    #[test]
    fn editor_chrome_uses_palette_from_data() {
        let canvas = shot(Args {
            size: (1280, 891),
            ..Args::default()
        });
        let c = &config::theme().colors;
        assert_eq!(canvas.pixel(2, 2), rgb(c.menu_bar).to_array()[..3]);
        assert_eq!(canvas.pixel(2, 40), rgb(c.panel).to_array()[..3]);
    }

    #[test]
    fn opening_a_menu_draws_more_than_the_closed_editor() {
        let closed = shot(Args {
            size: (640, 400),
            ..Args::default()
        });
        let open = shot(Args {
            size: (640, 400),
            click: Some((
                crate::config::window().margin[0]
                    + sentez_project::brand::TOP_BAR_LOGO_HEIGHT
                    + crate::config::theme().metrics.item_spacing[0]
                    + crate::config::window().menu_padding,
                crate::config::window().caption_height * 0.5,
            )),
            ..Args::default()
        });
        assert_ne!(closed.pixels(), open.pixels());
    }

    #[test]
    fn writes_a_png_file() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../shots/tests/roundtrip.png");
        let args = Args {
            size: (320, 200),
            screenshot: Some(path.clone()),
            ..Args::default()
        };
        run(&args).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");
    }
}

#[cfg(test)]
mod joint_capture;

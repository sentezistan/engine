use super::fallback::*;
use super::*;

fn camera(yaw: f32, pitch: f32) -> Camera {
    Camera {
        eye: Vec3::Z * 10.,
        yaw,
        pitch,
        ..Camera::default()
    }
}

#[test]
fn hit_is_the_visible_face_in_the_corner_area() {
    let viewport = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 600.));
    let area = area(viewport);
    assert!(viewport.contains_rect(area));
    assert!(area.center().x > viewport.center().x && area.center().y < viewport.center().y);
    assert_eq!(area.size(), Vec2::splat(92.0));
    assert_eq!(viewport.right() - area.left(), 100.0);
    assert_eq!(area.top() - viewport.top(), 8.0);
    // Looking down -Z shows the +Z face, which is Roblox's Back.
    assert_eq!(face_at(&camera(0., 0.), area, area.center()), Some(4));
    assert_eq!(face_at(&camera(0., 0.), area, area.left_top()), None);
}

#[test]
fn aligned_arrows_include_their_tips_without_moving_the_cube() {
    let viewport = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 600.));
    let body = area(viewport);
    let top = cube_center(body) - Vec2::Y * STYLE.arrow_offset;
    let straight = camera(0., 0.);
    let mouse = interaction_area(viewport, &straight, false);
    assert!(mouse.contains(top - Vec2::Y * STYLE.arrow_tip));
    let touch = interaction_area(viewport, &straight, true);
    assert!(touch.contains_rect(mouse));
    assert!(touch.width() > mouse.width());
    assert_eq!(interaction_area(viewport, &camera(0.5, 0.), true), body);
}

fn polygon_area(p: &[Pos2]) -> f32 {
    let twice: f32 = (0..p.len())
        .map(|i| {
            let (a, b) = (p[i], p[(i + 1) % p.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    twice.abs() / 2.
}

/// Faces must tile the outline of the eight corners: no gap and no overlap.
#[test]
fn visible_faces_close_the_cube_from_every_angle() {
    let center = Pos2::new(100., 100.);
    for step in 0..24 {
        for pitch in [-1.5, -1.0, -0.5, -0.1, 0., 0.1, 0.5, 1.0, 1.5] {
            let cam = camera(step as f32 * 0.27, pitch);
            let corners = (0..8)
                .map(|c| {
                    let sign = |bit: u32| if c >> bit & 1 == 0 { -1.0 } else { 1.0 };
                    project(&cam, center, Vec3::new(sign(0), sign(1), sign(2)))
                })
                .collect();
            let outline = polygon_area(&hull(corners));
            let faces: Vec<_> = (0..FACES.len()).filter(|&f| visible(&cam, f)).collect();
            assert!(!faces.is_empty() && faces.len() <= FACES.len() / 2);
            let covered: f32 = faces
                .iter()
                .map(|&f| polygon_area(&quad(&cam, center, f)))
                .sum();
            assert!(
                (covered - outline).abs() < outline * 1e-3,
                "yaw {} pitch {pitch}: {covered} of {outline}",
                cam.yaw
            );
        }
    }
}

/// The rounded body is closed: its triangles cover exactly the silhouette, once.
#[test]
fn the_rounded_body_covers_its_outline_without_gaps_or_overlap() {
    let center = Pos2::new(100., 100.);
    for step in 0..24 {
        for pitch in [-1.5, -0.5, 0., 0.5, 1.5] {
            let cam = camera(step as f32 * 0.27, pitch);
            let mut mesh = egui::Mesh::default();
            let points = (0..FACES.len())
                .flat_map(|f| shade_patch(&mut mesh, &cam, center, f, |_| Color32::WHITE))
                .collect();
            let outline = polygon_area(&hull(points));
            let covered: f32 = mesh
                .indices
                .chunks(3)
                .map(|t| {
                    let p: Vec<Pos2> = t.iter().map(|&i| mesh.vertices[i as usize].pos).collect();
                    polygon_area(&p)
                })
                .sum();
            assert!(
                (covered - outline).abs() < outline * 2e-2,
                "yaw {} pitch {pitch}: {covered} of {outline}",
                cam.yaw
            );
            // Rounded corners cut into the sharp cube.
            let sharp = (0..FACES.len())
                .filter(|&f| visible(&cam, f))
                .map(|f| polygon_area(&quad(&cam, center, f)))
                .sum::<f32>();
            assert!(outline < sharp);
        }
    }
}

#[test]
fn a_clicked_face_turns_the_camera_around_the_same_point() {
    for &(n, _, _) in FACES {
        let mut cam = camera(0.6, -0.35);
        let pivot = cam.eye + cam.forward() * 20.;
        let mut cube = ViewCube::default();
        cube.start(&cam, n, 20., 0.);
        assert!(cube.animate(&mut cam, 0.1));
        assert!(cube.animate(&mut cam, 10.));
        assert!(cam.forward().dot(-n) > 0.999, "{n:?} {:?}", cam.forward());
        assert!((cam.eye + cam.forward() * 20.).distance(pivot) < 0.001);
        assert!(!cube.animate(&mut cam, 11.));
    }
}

#[test]
fn quarter_turn_arrows_land_on_an_exact_face_after_near_alignment() {
    let cam = camera(0.01, -0.02);
    assert_eq!(cardinal(cam.right()), Vec3::X);
    assert_eq!(cardinal(cam.right().cross(cam.forward())), Vec3::Y);
}

#[test]
fn moving_the_camera_ends_the_turn() {
    let mut cam = camera(0., 0.);
    let mut cube = ViewCube::default();
    cube.start(&cam, Vec3::Y, 20., 0.);
    cam.eye += Vec3::X;
    assert!(!cube.animate(&mut cam, 0.1));
    assert_eq!(cam.pitch, 0.);
}

#[test]
fn a_click_on_the_cube_never_reaches_the_scene() {
    let ctx = egui::Context::default();
    let mut viewport = crate::viewport::Viewport::default();
    let mut s = crate::session::EditorSession::new();
    let selected = s.dm.borrow().root();
    s.selection = vec![selected];
    let screen = Rect::from_min_size(Pos2::ZERO, egui::vec2(800., 600.));
    let mut at = Pos2::ZERO;
    let mut time = 0.;
    let mut frame = |viewport: &mut crate::viewport::Viewport, events: Vec<egui::Event>| {
        time += 0.2;
        let input = egui::RawInput {
            time: Some(time),
            screen_rect: Some(screen),
            events,
            ..Default::default()
        };
        let mut rect = Rect::NOTHING;
        let _ = ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                rect = ui.available_rect_before_wrap();
                viewport.show(ui, &mut s);
            });
        });
        rect
    };
    let cube = area(frame(&mut viewport, Vec::new()));
    let face = (0..FACES.len())
        .max_by(|&a, &b| facing(&viewport.camera, a).total_cmp(&facing(&viewport.camera, b)))
        .unwrap();
    at += project(&viewport.camera, cube.center(), FACES[face].0).to_vec2();
    let before = (viewport.camera.yaw, viewport.camera.pitch);
    for pressed in [true, false] {
        frame(
            &mut viewport,
            vec![
                egui::Event::PointerMoved(at),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                },
            ],
        );
    }
    for _ in 0..4 {
        frame(&mut viewport, Vec::new());
    }
    assert_ne!(before, (viewport.camera.yaw, viewport.camera.pitch));
    assert_eq!(s.selection, vec![selected]);
}

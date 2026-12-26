//! The orientation cube: shows where the camera looks and turns it to a clicked face.

use crate::{config::Rgb, ui::rgb};
use egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Shape, Stroke, Ui, Vec2};
use sentez_render::camera::Camera;
use sentez_types::glam::Vec3;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Style {
    size: f32,
    /// Distance of the square's left edge from the viewport's right edge.
    right: f32,
    top: f32,
    /// Raises the cube within its square.
    lift: f32,
    half_edge: f32,
    /// Radius of the rounded edges and corners, as a fraction of the half edge.
    corner_radius: f32,
    corner_segments: u8,
    /// Distance of the eye from the cube's centre in half edges; smaller is stronger perspective.
    eye_distance: f32,
    /// Direction towards the light in view space, used to tell the faces apart.
    light: (f32, f32, f32),
    face: Rgb,
    face_shade: Rgb,
    face_hover: Rgb,
    outline: Rgb,
    outline_stroke: f32,
    text: Rgb,
    font_size: f32,
    /// Height of the lettering on a face, as a fraction of the half edge.
    text_height: f32,
    text_width: f32,
    text_anchor: f32,
    axis_font_size: f32,
    axis_start: f32,
    axis_length: f32,
    axis_stroke: f32,
    x: Rgb,
    y: Rgb,
    z: Rgb,
    arrow_offset: f32,
    arrow_size: f32,
    arrow_hit: f32,
    arrow: Rgb,
    arrow_hover: Rgb,
    duration: f32,
    axes: Vec<String>,
    faces: Vec<String>,
    /// Radians or studs of outside camera motion that end a turn.
    drift: f32,
}

static STYLE: LazyLock<Style> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/studio/view_cube.toml"
    ))
    .unwrap()
});

/// Outward normal, right and up of each face, in the order of `faces`.
const FACES: &[(Vec3, Vec3, Vec3)] = &[
    (Vec3::X, Vec3::NEG_Z, Vec3::Y),
    (Vec3::NEG_X, Vec3::Z, Vec3::Y),
    (Vec3::Y, Vec3::X, Vec3::NEG_Z),
    (Vec3::NEG_Y, Vec3::X, Vec3::Z),
    (Vec3::Z, Vec3::X, Vec3::Y),
    (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
];

struct Turn {
    pivot: Vec3,
    distance: f32,
    from: (f32, f32),
    to: (f32, f32),
    start: f64,
    last: (Vec3, f32, f32),
}

#[derive(Default)]
pub(super) struct ViewCube {
    turn: Option<Turn>,
}

pub(super) fn area(viewport: Rect) -> Rect {
    let s = &*STYLE;
    Rect::from_min_size(
        Pos2::new(viewport.right() - s.right, viewport.top() + s.top),
        Vec2::splat(s.size),
    )
}

fn cube_center(area: Rect) -> Pos2 {
    area.center() - egui::vec2(0.0, STYLE.lift)
}

fn project(camera: &Camera, center: Pos2, v: Vec3) -> Pos2 {
    let v = camera.view().transform_vector3(v);
    let scale = STYLE.half_edge * STYLE.eye_distance / (STYLE.eye_distance - v.z);
    center + egui::vec2(v.x, -v.y) * scale
}

/// Lettering laid flat on a face, so it turns and foreshortens with the cube.
fn lettering(ui: &Ui, camera: &Camera, center: Pos2, face: usize) -> egui::Mesh {
    let s = &*STYLE;
    let (n, u, v) = FACES[face];
    let galley = ui.fonts(|f| {
        f.layout_no_wrap(
            s.faces[face].clone(),
            FontId::proportional(s.font_size),
            rgb(s.text),
        )
    });
    let atlas = ui.fonts(|f| f.font_image_size());
    let size = galley.size();
    let scale = (s.text_height / size.y).min(s.text_width / size.x);
    let mut mesh = egui::Mesh::default();
    for row in &galley.rows {
        let base = mesh.vertices.len() as u32;
        for vertex in &row.visuals.mesh.vertices {
            let at = (vertex.pos - size.to_pos2().lerp(Pos2::ZERO, s.text_anchor)) * scale;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: project(camera, center, n + u * at.x - v * at.y),
                uv: Pos2::new(vertex.uv.x / atlas[0] as f32, vertex.uv.y / atlas[1] as f32),
                color: rgb(s.text),
            });
        }
        mesh.indices
            .extend(row.visuals.mesh.indices.iter().map(|i| base + i));
    }
    mesh
}

fn facing(camera: &Camera, face: usize) -> f32 {
    camera.view().transform_vector3(FACES[face].0).z
}

/// A face is seen when the eye lies in front of its plane, not merely when it leans forward.
fn visible(camera: &Camera, face: usize) -> bool {
    facing(camera, face) > 1. / STYLE.eye_distance
}

fn hull(mut points: Vec<Pos2>) -> Vec<Pos2> {
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let turn = |o: Pos2, a: Pos2, b: Pos2| (a.x - o.x) * (b.y - o.y) - (a.y - o.y) * (b.x - o.x);
    let mut out: Vec<Pos2> = Vec::new();
    for _ in 0..2 {
        let start = out.len();
        for &p in &points {
            while out.len() >= start + 2 && turn(out[out.len() - 2], out[out.len() - 1], p) <= 0. {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        points.reverse();
    }
    out
}

fn inside(points: &[Pos2], p: Pos2) -> bool {
    let mut sign = 0.0;
    (0..points.len()).all(|i| {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if cross * sign < 0. {
            return false;
        }
        if cross != 0. {
            sign = cross;
        }
        true
    })
}

fn quad(camera: &Camera, center: Pos2, face: usize) -> Vec<Pos2> {
    let (n, u, v) = FACES[face];
    [-u - v, u - v, u + v, -u + v]
        .map(|corner| project(camera, center, n + corner))
        .to_vec()
}

/// Grid of one face over the rounded cube: each vertex's position and outward normal. The face
/// reaches to the middle of its edges, so the six patches close the body.
fn patch(face: usize) -> (Vec<(Vec3, Vec3)>, usize) {
    let s = &*STYLE;
    let (n, u, v) = FACES[face];
    let radius = s.corner_radius.clamp(0., 1.);
    let flat = 1. - radius;
    let steps = s.corner_segments.max(1);
    // Cube coordinates whose rounded image is spread evenly along the quarter circle.
    let rim = (0..=steps).map(|k| {
        let angle = std::f32::consts::FRAC_PI_4 * f32::from(k) / f32::from(steps);
        flat + radius * angle.tan()
    });
    let marks: Vec<f32> = rim.clone().rev().map(|a| -a).chain(rim).collect();
    let mut grid = Vec::with_capacity(marks.len() * marks.len());
    for &b in &marks {
        for &a in &marks {
            let on_cube = n + u * a + v * b;
            let core = on_cube.clamp(Vec3::splat(-flat), Vec3::splat(flat));
            let normal = (on_cube - core).normalize_or(n);
            grid.push((core + normal * radius, normal));
        }
    }
    (grid, marks.len())
}

/// Appends the front facing triangles of one face patch. The body is convex, so those never
/// overlap and need no sorting. Returns the projected points for the silhouette.
fn shade_patch(
    mesh: &mut egui::Mesh,
    camera: &Camera,
    center: Pos2,
    face: usize,
    color: impl Fn(Vec3) -> Color32,
) -> Vec<Pos2> {
    let (grid, row) = patch(face);
    let base = mesh.vertices.len() as u32;
    let points: Vec<Pos2> = grid
        .iter()
        .map(|&(at, _)| project(camera, center, at))
        .collect();
    for (&pos, &(_, normal)) in points.iter().zip(&grid) {
        mesh.colored_vertex(pos, color(camera.view().transform_vector3(normal)));
    }
    let front = |i: usize, j: usize, k: usize| {
        let (a, b) = (points[j] - points[i], points[k] - points[i]);
        // Screen y points down, so outward faces wind clockwise here.
        a.x * b.y - a.y * b.x < 0.
    };
    for y in 0..row - 1 {
        for x in 0..row - 1 {
            let i = y * row + x;
            for [a, b, c] in [[i, i + 1, i + row + 1], [i, i + row + 1, i + row]] {
                if front(a, b, c) {
                    mesh.add_triangle(base + a as u32, base + b as u32, base + c as u32);
                }
            }
        }
    }
    points
}

/// The visible face under `p`.
fn face_at(camera: &Camera, area: Rect, p: Pos2) -> Option<usize> {
    (0..FACES.len())
        .filter(|&f| visible(camera, f))
        .find(|&f| inside(&quad(camera, cube_center(area), f), p))
}

/// Yaw and pitch that look straight at the face with outward normal `n`.
fn look_at_face(camera: &Camera, n: Vec3) -> (f32, f32) {
    let limit = sentez_render::style().camera.pitch_limit;
    if n.y.abs() > n.x.abs().max(n.z.abs()) {
        let quarter = std::f32::consts::FRAC_PI_2;
        let yaw = (camera.yaw / quarter).round() * quarter;
        return (yaw, -limit * n.y.signum());
    }
    (n.x.atan2(n.z), 0.)
}

impl ViewCube {
    fn start(&mut self, camera: &Camera, normal: Vec3, distance: f32, now: f64) {
        self.turn = Some(Turn {
            pivot: camera.eye + camera.forward() * distance,
            distance,
            from: (camera.yaw, camera.pitch),
            to: look_at_face(camera, normal),
            start: now,
            last: (camera.eye, camera.yaw, camera.pitch),
        });
    }

    /// Advances a running turn; any other camera input ends it.
    pub fn animate(&mut self, camera: &mut Camera, now: f64) -> bool {
        let Some(turn) = &mut self.turn else {
            return false;
        };
        // The DataModel round trip perturbs the last bits, so compare with a tolerance.
        let (eye, yaw, pitch) = turn.last;
        let drift =
            eye.distance(camera.eye) + (yaw - camera.yaw).abs() + (pitch - camera.pitch).abs();
        if drift > STYLE.drift {
            self.turn = None;
            return false;
        }
        let t = (((now - turn.start) as f32) / STYLE.duration).clamp(0., 1.);
        let k = egui::emath::easing::cubic_in_out(t);
        let tau = std::f32::consts::TAU;
        let turned = (turn.to.0 - turn.from.0 + tau / 2.).rem_euclid(tau) - tau / 2.;
        camera.yaw = turn.from.0 + turned * k;
        camera.pitch = turn.from.1 + (turn.to.1 - turn.from.1) * k;
        camera.eye = turn.pivot - camera.forward() * turn.distance;
        turn.last = (camera.eye, camera.yaw, camera.pitch);
        if t >= 1. {
            self.turn = None;
        }
        true
    }

    /// Draws the cube; a click turns the camera about the point `distance` ahead of it.
    pub fn show(
        &mut self,
        ui: &Ui,
        painter: &Painter,
        viewport: Rect,
        camera: &Camera,
        distance: f32,
    ) {
        let s = &*STYLE;
        let area = area(viewport);
        let center = cube_center(area);
        let (pointer, clicked, now) =
            ui.input(|i| (i.pointer.hover_pos(), i.pointer.primary_clicked(), i.time));
        let hover = pointer.filter(|p| area.contains(*p));
        let over = hover.and_then(|p| face_at(camera, area, p));
        let origin = Vec3::splat(-s.axis_start);
        let axes_in_front = camera.view().transform_vector3(origin).z > 0.;
        let draw_axes = || {
            for (i, axis) in Vec3::AXES.into_iter().enumerate() {
                let color = rgb([s.x, s.y, s.z][i]);
                let end = project(camera, center, origin + axis * s.axis_length);
                painter.line_segment(
                    [project(camera, center, origin), end],
                    Stroke::new(s.axis_stroke, color),
                );
                painter.text(
                    end,
                    Align2::CENTER_CENTER,
                    &s.axes[i],
                    FontId::proportional(s.axis_font_size),
                    color,
                );
            }
        };
        if !axes_in_front {
            draw_axes();
        }
        let mix = |a: Rgb, b: Rgb, t: f32| {
            let c = |i: usize| (f32::from(a[i]) + (f32::from(b[i]) - f32::from(a[i])) * t) as u8;
            Color32::from_rgb(c(0), c(1), c(2))
        };
        let light = Vec3::from(s.light).normalize_or_zero();
        let mut body = egui::Mesh::default();
        let mut silhouette = Vec::new();
        // Patches of faces turned away still show their rounded rim.
        for face in 0..FACES.len() {
            silhouette.extend(shade_patch(&mut body, camera, center, face, |normal| {
                if over == Some(face) {
                    rgb(s.face_hover)
                } else {
                    mix(s.face_shade, s.face, normal.dot(light).clamp(0., 1.))
                }
            }));
        }
        painter.add(Shape::mesh(body));
        painter.add(Shape::closed_line(
            hull(silhouette),
            Stroke::new(s.outline_stroke, rgb(s.outline)),
        ));
        for face in (0..FACES.len()).filter(|&f| visible(camera, f)) {
            painter.add(Shape::mesh(lettering(ui, camera, center, face)));
        }
        if axes_in_front {
            draw_axes();
        }
        let mut target = over.map(|f| FACES[f].0);
        if camera.forward().abs().max_element()
            > sentez_render::style().camera.pitch_limit.sin() - s.drift
        {
            let right = camera.right();
            let up = right.cross(camera.forward());
            for (offset, normal) in [
                (egui::vec2(-1., 0.), -right),
                (egui::vec2(1., 0.), right),
                (egui::vec2(0., -1.), up),
                (egui::vec2(0., 1.), -up),
            ] {
                let at = center + offset * s.arrow_offset;
                let side = egui::vec2(-offset.y, offset.x);
                let hovered = hover.is_some_and(|p| {
                    Rect::from_center_size(at, Vec2::splat(s.arrow_hit)).contains(p)
                });
                if hovered {
                    target = Some(normal);
                }
                let base = at - offset * s.arrow_size;
                painter.add(Shape::convex_polygon(
                    vec![
                        at + offset * (s.arrow_size + 1.0),
                        base + side * s.arrow_size,
                        base - side * s.arrow_size,
                    ],
                    rgb(if hovered { s.arrow_hover } else { s.arrow }),
                    Stroke::NONE,
                ));
            }
        }
        if let Some(normal) = target {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            if clicked {
                self.start(camera, normal, distance, now);
            }
        }
        if self.turn.is_some() {
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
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
                        let p: Vec<Pos2> =
                            t.iter().map(|&i| mesh.vertices[i as usize].pos).collect();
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
}

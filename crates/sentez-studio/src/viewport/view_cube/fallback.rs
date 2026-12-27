use super::*;
pub(super) fn project(camera: &Camera, center: Pos2, v: Vec3) -> Pos2 {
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

pub(super) fn facing(camera: &Camera, face: usize) -> f32 {
    camera.view().transform_vector3(FACES[face].0).z
}

/// A face is seen when the eye lies in front of its plane, not merely when it leans forward.
pub(super) fn visible(camera: &Camera, face: usize) -> bool {
    facing(camera, face) > 1. / STYLE.eye_distance
}

pub(super) fn hull(mut points: Vec<Pos2>) -> Vec<Pos2> {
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

pub(super) fn quad(camera: &Camera, center: Pos2, face: usize) -> Vec<Pos2> {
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
pub(super) fn shade_patch(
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
pub(super) fn face_at(camera: &Camera, area: Rect, p: Pos2) -> Option<usize> {
    (0..FACES.len())
        .filter(|&f| visible(camera, f))
        .find(|&f| inside(&quad(camera, cube_center(area), f), p))
}

pub(super) fn draw(
    ui: &Ui,
    painter: &Painter,
    camera: &Camera,
    area: Rect,
    hover: Option<Pos2>,
) -> Option<usize> {
    let s = &*STYLE;
    let center = cube_center(area);
    let over = hover.and_then(|p| face_at(camera, area, p));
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
    over
}

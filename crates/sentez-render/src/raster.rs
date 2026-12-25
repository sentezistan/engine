use crate::camera::Camera;
use crate::mesh::unit_mesh;
use crate::scene::Scene;
use crate::style::style;
use crate::surface::{Surface, TRIANGLES};
use sentez_types::glam::{Vec2, Vec3};
use sentez_types::InstanceId;

#[derive(Clone, Debug)]
pub struct ScreenPoly {
    pub points: Vec<Vec2>,
    pub rgba: [u8; 4],
    pub id: InstanceId,
    /// Distance of the farthest vertex; the list is sorted by this, far to near.
    pub depth: f32,
    /// `Decal` / `Texture` triangles lying on this face, painted right after it.
    pub textured: Vec<Textured>,
}

#[derive(Clone, Debug)]
pub struct Textured {
    pub image: String,
    pub rgba: [u8; 4],
    /// Triangle list of screen position and texture coordinate.
    pub vertices: Vec<(Vec2, Vec2)>,
}

type Corner = (Vec3, Vec2);

/// Splits a view-space triangle until affine texture mapping of each piece is close to perspective.
fn subdivide(tri: [Corner; 3], budget: u32, camera: &Camera, size: Vec2, out: &mut Textured) {
    let cfg = &style().surface;
    let screen = tri.map(|c| camera.to_screen(c.0, size));
    let low = screen[0].min(screen[1]).min(screen[2]);
    let high = screen[0].max(screen[1]).max(screen[2]);
    if high.cmplt(Vec2::ZERO).any() || low.cmpgt(size).any() {
        return;
    }
    let depths = tri.map(|c| -c.0.z);
    let near = depths[0].min(depths[1]).min(depths[2]);
    let far = depths[0].max(depths[1]).max(depths[2]);
    let edges = [(0, 1, 2), (1, 2, 0), (2, 0, 1)];
    let length = |e: &(usize, usize, usize)| screen[e.0].distance(screen[e.1]);
    let longest = edges
        .into_iter()
        .max_by(|a, b| length(a).total_cmp(&length(b)));
    match longest {
        Some(e) if budget > 0 && far > near * cfg.split_ratio && length(&e) > cfg.split_pixels => {
            let (a, b, c) = (tri[e.0], tri[e.1], tri[e.2]);
            let mid = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            subdivide([a, mid, c], budget - 1, camera, size, out);
            subdivide([mid, b, c], budget - 1, camera, size, out);
        }
        _ => out
            .vertices
            .extend(screen.into_iter().zip(tri.map(|c| c.1))),
    }
}

fn textured(surface: &Surface, light: f32, camera: &Camera, size: Vec2) -> Textured {
    let shade = |c: f32| (c * light * f32::from(u8::MAX)).clamp(0.0, f32::from(u8::MAX)) as u8;
    let color = surface.color;
    let mut out = Textured {
        image: surface.image.clone(),
        rgba: [
            shade(color.r),
            shade(color.g),
            shade(color.b),
            (surface.alpha * f32::from(u8::MAX)) as u8,
        ],
        vertices: Vec::new(),
    };
    let view = camera.view();
    let near = style().camera.near;
    for tri in TRIANGLES {
        // Clip position and texture coordinate together against the near plane.
        let poly = tri.map(|i| (view.transform_point3(surface.corners[i]), surface.uv[i]));
        let mut clipped: Vec<Corner> = Vec::new();
        for (i, &a) in poly.iter().enumerate() {
            let b = poly[(i + 1) % poly.len()];
            let (a_in, b_in) = (a.0.z <= -near, b.0.z <= -near);
            if a_in {
                clipped.push(a);
            }
            if a_in != b_in {
                let t = (-near - a.0.z) / (b.0.z - a.0.z);
                clipped.push((a.0.lerp(b.0, t), a.1.lerp(b.1, t)));
            }
        }
        for i in 1..clipped.len().saturating_sub(1) {
            let piece = [clipped[0], clipped[i], clipped[i + 1]];
            subdivide(piece, style().surface.split_depth, camera, size, &mut out);
        }
    }
    out
}

/// Clips a view-space polygon against the near plane (z = -near).
fn clip_near(poly: &[Vec3], near: f32) -> Vec<Vec3> {
    let inside = |v: Vec3| v.z <= -near;
    let mut out = Vec::new();
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        match (inside(a), inside(b)) {
            (true, true) => out.push(b),
            (true, false) => out.push(a.lerp(b, (-near - a.z) / (b.z - a.z))),
            (false, true) => {
                out.push(a.lerp(b, (-near - a.z) / (b.z - a.z)));
                out.push(b);
            }
            _ => {}
        }
    }
    out
}

/// Reference renderer. Painter's algorithm is imperfect for interpenetrating geometry;
/// the GPU backend (depth buffer) supersedes it.
pub fn rasterize(scene: &Scene, camera: &Camera, size: Vec2) -> Vec<ScreenPoly> {
    let st = style();
    let view = camera.view();
    let mut out = Vec::new();
    let ambient = st.lighting.night_ambient
        + (st.lighting.ambient - st.lighting.night_ambient) * scene.daylight;
    let diffuse = st.lighting.diffuse * scene.daylight;
    let light = |n: Vec3| {
        (ambient + diffuse * (-scene.light_dir).dot(n).max(0.0)).clamp(0.0, 1.2)
    };

    for part in scene.cpu_parts() {
        let mesh = unit_mesh(part.shape);
        let size3 = part.size.to_glam();
        let world: Vec<Vec3> = mesh
            .verts
            .iter()
            .map(|v| part.cframe.to_affine().transform_point3(*v * size3))
            .collect();
        let center = part.cframe.position.to_glam();
        let [cr, cg, cb] = part.color.to_rgb8();
        let alpha = ((1.0 - part.transparency) * 255.0) as u8;

        for face in &mesh.faces {
            let pts: Vec<Vec3> = face.iter().map(|i| world[*i]).collect();
            let mut n = (pts[1] - pts[0]).cross(pts[2] - pts[0]).normalize_or_zero();
            let centroid = pts.iter().copied().sum::<Vec3>() / pts.len() as f32;
            if n.dot(centroid - center) < 0.0 {
                n = -n;
            }
            if n.dot(camera.eye - centroid) <= 0.0 {
                continue; // back face
            }
            let view_pts: Vec<Vec3> = pts.iter().map(|p| view.transform_point3(*p)).collect();
            let clipped = clip_near(&view_pts, st.camera.near);
            if clipped.len() < 3 {
                continue;
            }
            let lit = light(n);
            let shade = |c: u8| (c as f32 * lit).min(255.0) as u8;
            let textured = scene
                .surfaces
                .iter()
                .filter(|s| s.host == part.id && (s.normal - n).length_squared() < 1.0)
                .map(|s| textured(s, lit, camera, size))
                .collect();
            out.push(ScreenPoly {
                textured,
                points: clipped.iter().map(|v| camera.to_screen(*v, size)).collect(),
                rgba: [shade(cr), shade(cg), shade(cb), alpha],
                id: part.id,
                depth: clipped.iter().map(|v| v.length()).fold(0.0, f32::max),
            });
        }
    }
    // A fully transparent Part draws no face, but its decals stay visible.
    for surface in &scene.surfaces {
        if scene.cpu_parts().any(|p| p.id == surface.host)
            || surface.normal.dot(camera.eye - surface.corners[0]) <= 0.0
        {
            continue;
        }
        let lit = light(surface.normal);
        out.push(ScreenPoly {
            points: Vec::new(),
            rgba: Default::default(),
            id: surface.host,
            depth: surface
                .corners
                .iter()
                .map(|c| c.distance(camera.eye))
                .fold(0.0, f32::max),
            textured: vec![textured(surface, lit, camera, size)],
        });
    }
    out.sort_by(|a, b| b.depth.total_cmp(&a.depth));
    out
}

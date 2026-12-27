use super::{inside, mesh, Camera, Color32, Pos2, Vec3, FACES, STYLE};
use egui::{Mesh, Painter, TextureHandle, Ui};
use sentez_types::glam::Mat3;
use std::path::PathBuf;

fn studio_roots() -> Vec<PathBuf> {
    let mut versions = Vec::new();
    for key in &STYLE.roots {
        let Some(dir) = std::env::var_os(key) else {
            continue;
        };
        let root = PathBuf::from(dir).join(&STYLE.versions);
        if let Ok(entries) = root.read_dir() {
            for entry in entries.flatten() {
                let path = entry.path();
                let exe = path.join(&STYLE.executable);
                if exe.is_file() {
                    versions.push((exe.metadata().and_then(|m| m.modified()).ok(), path));
                }
            }
        }
    }
    versions.sort_by_key(|item| std::cmp::Reverse(item.0));
    let local = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(&STYLE.local_content);
    std::iter::once(local)
        .chain(versions.into_iter().map(|(_, p)| p))
        .collect()
}

struct Triangle {
    points: [Vec3; 3],
    light: [Color32; 3],
    normal: Vec3,
    decals: Vec<(usize, [Pos2; 3])>,
}

impl Triangle {
    fn prepare(vertices: [mesh::Vertex; 3]) -> Self {
        let s = &*STYLE;
        let points = vertices.map(|v| v.position / s.mesh_scale);
        let normal = vertices
            .iter()
            .map(|v| v.normal)
            .sum::<Vec3>()
            .normalize_or_zero();
        let light = vertices.map(|v| {
            let factor = ((s.ambient + s.diffuse * v.normal.dot(Vec3::ONE.normalize()).max(0.0))
                / f32::from(u8::MAX))
            .min(1.);
            let [r, g, b] = s.body.map(|c| (f32::from(c) * factor) as u8);
            Color32::from_rgba_unmultiplied(r, g, b, s.body_alpha)
        });
        let decals = FACES
            .iter()
            .enumerate()
            .filter_map(|(i, &(axis, u, v))| {
                if axis.dot(normal) < normal.abs().max_element() - s.normal_epsilon {
                    return None;
                }
                Some((
                    i,
                    points.map(|p| egui::pos2((1. + p.dot(u)) * 0.5, (1. - p.dot(v)) * 0.5)),
                ))
            })
            .collect();
        Self {
            points,
            light,
            normal,
            decals,
        }
    }
}

struct Frame {
    rotation: Mat3,
    center: Pos2,
    body: Mesh,
    layers: Vec<(usize, [Pos2; 8], Mesh)>,
}

impl Frame {
    fn project(rotation: Mat3, center: Pos2, triangles: &[Triangle]) -> Self {
        let s = &*STYLE;
        let screen = |p: Vec3| {
            let v: Vec3 = rotation * p;
            center + egui::vec2(v.x, -v.y) * s.half_edge
        };
        let mut body = Mesh::default();
        let mut faces: [Mesh; 6] = Default::default();
        for triangle in triangles {
            if (rotation * triangle.normal).z <= 0. {
                continue;
            }
            let points = triangle.points.map(screen);
            let start = body.vertices.len() as u32;
            for (p, color) in points.into_iter().zip(triangle.light) {
                body.colored_vertex(p, color);
            }
            body.add_triangle(start, start + 1, start + 2);
            for &(i, uv) in &triangle.decals {
                let layer = &mut faces[i];
                let start = layer.vertices.len() as u32;
                for (pos, uv) in points.into_iter().zip(uv) {
                    layer.vertices.push(egui::epaint::Vertex {
                        pos,
                        uv,
                        color: Color32::from_white_alpha(s.decal_alpha),
                    });
                }
                layer.add_triangle(start, start + 1, start + 2);
            }
        }
        let depth = |i: usize| (rotation * FACES[i].0).z;
        let mut layers = Vec::new();
        for (i, mesh) in faces.into_iter().enumerate() {
            if depth(i) <= s.depth_epsilon {
                continue;
            }
            let (n, u, v) = FACES[i];
            let k = s.bevel;
            let polygon = [
                (-1., -k),
                (-k, -1.),
                (k, -1.),
                (1., -k),
                (1., k),
                (k, 1.),
                (-k, 1.),
                (-1., k),
            ]
            .map(|(x, y)| screen(n + x * u + y * v));
            layers.push((i, polygon, mesh));
        }
        layers.sort_by(|a, b| depth(a.0).total_cmp(&depth(b.0)));
        Self {
            rotation,
            center,
            body,
            layers,
        }
    }
}

pub(super) struct Installed {
    triangles: Vec<Triangle>,
    textures: Vec<[TextureHandle; 2]>,
    frame: Option<Frame>,
}

impl Installed {
    pub fn load(ui: &Ui) -> Option<Self> {
        studio_roots().into_iter().find_map(|root| {
            let read = |name: &str| {
                STYLE
                    .content_dirs
                    .iter()
                    .find_map(|dir| std::fs::read(root.join(dir).join(name)).ok())
            };
            let geometry = mesh::parse(&read(&STYLE.geometry)?)?;
            if geometry.is_empty() {
                return None;
            }
            let mut textures = Vec::new();
            for label in &STYLE.faces {
                let texture = |suffix: &str| {
                    let path = format!(
                        "{}{}{suffix}.png",
                        &STYLE.textures,
                        label.to_ascii_lowercase()
                    );
                    let img = image::load_from_memory(&read(&path)?).ok()?.into_rgba8();
                    let pixels = egui::ColorImage::from_rgba_unmultiplied(
                        [img.width() as usize, img.height() as usize],
                        img.as_raw(),
                    );
                    Some(
                        ui.ctx()
                            .load_texture(path, pixels, egui::TextureOptions::LINEAR),
                    )
                };
                textures.push([texture("")?, texture(&STYLE.hover_suffix)?]);
            }
            Some(Self {
                triangles: geometry.into_iter().map(Triangle::prepare).collect(),
                textures,
                frame: None,
            })
        })
    }

    pub fn draw(
        &mut self,
        painter: &Painter,
        camera: &Camera,
        center: Pos2,
        pointer: Option<Pos2>,
    ) -> Option<usize> {
        let rotation = Mat3::from_mat4(camera.view());
        if self
            .frame
            .as_ref()
            .is_none_or(|f| f.rotation != rotation || f.center != center)
        {
            self.frame = Some(Frame::project(rotation, center, &self.triangles));
        }
        let frame = self.frame.as_ref()?;
        painter.add(egui::Shape::mesh(frame.body.clone()));
        let mut hit = None;
        for (i, polygon, mesh) in &frame.layers {
            let hover = pointer.is_some_and(|p| inside(polygon, p));
            if hover {
                hit = Some(*i);
            }
            let mut layer = mesh.clone();
            layer.texture_id = self.textures[*i][usize::from(hover)].id();
            painter.add(egui::Shape::mesh(layer));
        }
        hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn front_projection_clips_corners_and_culls_the_back() {
        let frame = Frame::project(Mat3::IDENTITY, Pos2::ZERO, &[]);
        assert_eq!(frame.layers.len(), 1);
        let (i, polygon, _) = &frame.layers[0];
        assert_eq!(*i, 4);
        assert!(inside(polygon, Pos2::ZERO));
        assert!(inside(polygon, egui::pos2(29., 0.)));
        assert!(!inside(polygon, egui::pos2(28., 28.)));
    }
}

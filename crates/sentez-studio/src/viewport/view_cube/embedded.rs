use super::{inside, mesh, Camera, Color32, Pos2, Vec3, FACES, STYLE};
use egui::{Mesh, Painter, TextureHandle, Ui};
use sentez_types::glam::Mat3;
const GEOMETRY: &[u8] = include_bytes!("../../../../../data/studio/view_selector/Basic.mesh");
const DECALS: [[&[u8]; 2]; 6] = [
    [
        include_bytes!("../../../../../data/studio/view_selector/right.png"),
        include_bytes!("../../../../../data/studio/view_selector/right_hover.png"),
    ],
    [
        include_bytes!("../../../../../data/studio/view_selector/left.png"),
        include_bytes!("../../../../../data/studio/view_selector/left_hover.png"),
    ],
    [
        include_bytes!("../../../../../data/studio/view_selector/top.png"),
        include_bytes!("../../../../../data/studio/view_selector/top_hover.png"),
    ],
    [
        include_bytes!("../../../../../data/studio/view_selector/bottom.png"),
        include_bytes!("../../../../../data/studio/view_selector/bottom_hover.png"),
    ],
    [
        include_bytes!("../../../../../data/studio/view_selector/back.png"),
        include_bytes!("../../../../../data/studio/view_selector/back_hover.png"),
    ],
    [
        include_bytes!("../../../../../data/studio/view_selector/front.png"),
        include_bytes!("../../../../../data/studio/view_selector/front_hover.png"),
    ],
];

// The viewport and snapshot rasterizer blend premultiplied sRGB channels.
fn tint([r, g, b]: [u8; 3], alpha: u8) -> Color32 {
    Color32::from_rgb(r, g, b).gamma_multiply(f32::from(alpha) / f32::from(u8::MAX))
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
        let unit = f32::from(u8::MAX);
        let ambient = s.ambient / unit;
        let directional = s.diffuse / unit;
        let direction = Vec3::ONE.normalize();
        let light = vertices.map(|v| {
            let factor = (ambient + directional * v.normal.dot(direction).max(0.)).min(1.);
            let [r, g, b] = s.body.map(|c| (f32::from(c) * factor) as u8);
            tint([r, g, b], s.body_alpha)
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
                        color: tint([u8::MAX; 3], s.decal_alpha),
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

pub(super) struct Model {
    triangles: Vec<Triangle>,
    textures: Vec<[TextureHandle; 2]>,
    frame: Option<Frame>,
}

impl Model {
    pub fn load(ui: &Ui) -> Option<Self> {
        let geometry = mesh::parse(GEOMETRY)?;
        if geometry.is_empty() {
            return None;
        }
        let mut textures = Vec::new();
        for (i, [normal, hover]) in DECALS.into_iter().enumerate() {
            let texture = |bytes: &[u8], highlighted: bool| {
                let path = format!("selector-{i}-{highlighted}");
                let img = image::load_from_memory(bytes).ok()?.into_rgba8();
                let pixels = egui::ColorImage {
                    size: [img.width() as usize, img.height() as usize],
                    pixels: img
                        .pixels()
                        .map(|p| {
                            let [r, g, b, a] = p.0;
                            tint([r, g, b], a)
                        })
                        .collect(),
                };
                Some(
                    ui.ctx()
                        .load_texture(path, pixels, egui::TextureOptions::LINEAR),
                )
            };
            textures.push([texture(normal, false)?, texture(hover, true)?]);
        }
        Some(Self {
            triangles: geometry.into_iter().map(Triangle::prepare).collect(),
            textures,
            frame: None,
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
        let hit = pointer.and_then(|p| {
            frame
                .layers
                .iter()
                .rev()
                .find(|(_, polygon, _)| inside(polygon, p))
                .map(|(i, _, _)| *i)
        });
        for (i, _, mesh) in &frame.layers {
            let hover = Some(*i) == hit;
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
    fn selector_matches_lit_and_shadowed_vertex_colors() {
        let vertex = |normal| mesh::Vertex {
            position: Vec3::ZERO,
            normal,
        };
        let triangle = Triangle::prepare([vertex(Vec3::X), vertex(Vec3::NEG_X), vertex(Vec3::Y)]);
        assert_eq!(
            triangle.light[0],
            Color32::from_rgba_premultiplied(91, 94, 100, 128)
        );
        assert_eq!(
            triangle.light[1],
            Color32::from_rgba_premultiplied(71, 73, 78, 128)
        );
        assert_eq!(STYLE.decal_alpha, 204);
        assert_eq!(tint([u8::MAX; 3], STYLE.decal_alpha).to_array(), [204; 4]);
    }
    #[test]
    fn embedded_geometry_and_decals_decode() {
        let triangles = mesh::parse(GEOMETRY).unwrap();
        assert!(!triangles.is_empty());
        assert_eq!(DECALS.len(), FACES.len());
        for [normal, hover] in DECALS {
            let dimensions = |bytes: &[u8]| {
                image::load_from_memory(bytes)
                    .unwrap()
                    .into_rgba8()
                    .dimensions()
            };
            assert_eq!(dimensions(normal), dimensions(hover));
            assert_ne!(normal, hover);
        }
    }
    #[test]
    fn oblique_projection_matches_selector_face_centers() {
        let center = egui::pos2(746., 149.);
        let rotation = Mat3::from_rotation_x(0.45) * Mat3::from_rotation_y(-0.7);
        let frame = Frame::project(rotation, center, &[]);
        assert_eq!(frame.layers.len(), 3);
        for (face, polygon, _) in frame.layers {
            let direction = rotation * FACES[face].0;
            assert!(direction.z > 0.);
            let expected = center + egui::vec2(direction.x, -direction.y) * 29.;
            assert!(inside(&polygon, expected));
            let centroid = polygon
                .iter()
                .fold(egui::Vec2::ZERO, |sum, point| sum + point.to_vec2())
                / 8.;
            assert!((centroid - expected.to_vec2()).length() < 0.001);
        }
    }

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

use crate::gizmo::View;
use crate::ui::rgb;
use egui::{Painter, Stroke};
use sentez_render::{style, Scene};
use sentez_types::glam::Vec3;
use sentez_types::InstanceId;

const EDGES: [(usize, usize); 12] = [
    (0, 1),
    (2, 3),
    (4, 5),
    (6, 7),
    (0, 2),
    (1, 3),
    (4, 6),
    (5, 7),
    (0, 4),
    (1, 5),
    (2, 6),
    (3, 7),
];

use sentez_dom::DataModel;
use sentez_render::DrawPart;
use sentez_types::glam::Mat3;
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) center: Vec3,
    axes: Mat3,
    half: Vec3,
}
impl Bounds {
    pub(super) fn new(cframe: &sentez_types::CFrame, size: sentez_types::Vector3) -> Self {
        Self {
            center: cframe.position.to_glam(),
            axes: cframe.rotation,
            half: size.to_glam() / 2.0,
        }
    }
    pub(super) fn part(p: &DrawPart) -> Self {
        Self::new(&p.cframe, p.size)
    }
    pub(super) fn from_transform(xf: crate::gizmo::frame::PartXf) -> Self {
        Self {
            center: xf.position,
            axes: xf.rotation,
            half: xf.size / 2.,
        }
    }
    pub(super) fn union(parts: &[Self]) -> Self {
        let mut lo = Vec3::splat(f32::INFINITY);
        let mut hi = -lo;
        for p in parts {
            let r = p.axes;
            let e =
                r.x_axis.abs() * p.half.x + r.y_axis.abs() * p.half.y + r.z_axis.abs() * p.half.z;
            lo = lo.min(p.center - e);
            hi = hi.max(p.center + e);
        }
        Self {
            center: (lo + hi) / 2.0,
            half: (hi - lo) / 2.0,
            axes: Mat3::IDENTITY,
        }
    }
    pub(super) fn vertices(self) -> [Vec3; 8] {
        std::array::from_fn(|i| {
            let sign = |bit: usize| if i & bit == 0 { -1. } else { 1. };
            self.center + self.axes * (Vec3::new(sign(1), sign(2), sign(4)) * self.half)
        })
    }
    fn silhouette(self, view: &View) -> impl Iterator<Item = [egui::Pos2; 2]> {
        let camera = view.camera;
        let eye = self.axes.transpose() * (camera.eye - self.center);
        let vertices = self.vertices().map(|v| camera.view().transform_point3(v));
        let near = -style().camera.near;
        let size = sentez_types::glam::Vec2::new(view.rect.width(), view.rect.height());
        let origin = view.rect.min;
        let camera = camera.clone();
        EDGES.into_iter().filter_map(move |(a, b)| {
            let front = (0..3)
                .filter(|axis| {
                    let bit = 1 << axis;
                    let sign = if a & bit == 0 { -1. } else { 1. };
                    a ^ b != bit && eye[*axis] * sign > self.half[*axis]
                })
                .count();
            if front != 1 {
                return None;
            }
            let (mut from, mut to) = (vertices[a], vertices[b]);
            if from.z > near && to.z > near {
                return None;
            }
            if from.z > near || to.z > near {
                let cut = from.lerp(to, (near - from.z) / (to.z - from.z));
                if from.z > near {
                    from = cut
                } else {
                    to = cut
                }
            }
            Some([from, to].map(|v| {
                let p = camera.to_screen(v, size);
                origin + egui::vec2(p.x, p.y)
            }))
        })
    }
    fn draw(self, painter: &Painter, view: &View, alpha: f32) {
        let st = &style().selection;
        let stroke = Stroke::new(st.outline_width, rgb(st.outline).gamma_multiply(alpha));
        for segment in self.silhouette(view) {
            painter.line_segment(segment, stroke);
        }
    }
}
#[derive(Default)]
pub struct Plan {
    pub ids: Vec<InstanceId>,
    boxes: Vec<Bounds>,
    total: Option<Bounds>,
}
impl Plan {
    #[cfg(test)]
    pub(super) fn boxes_len(&self) -> usize {
        self.boxes.len()
    }
    pub fn new(dm: &DataModel, selection: &[InstanceId]) -> Self {
        let mut plan = Self::default();
        let Some(workspace) = dm.find_service(sentez_types::names::Workspace) else {
            return plan;
        };
        let mut all = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for &id in selection {
            if id != workspace && !dm.is_descendant_of(id, workspace) {
                continue;
            }
            let mut group = Vec::new();
            let mut direct = false;
            for part in std::iter::once(id).chain(dm.descendants(id)) {
                if !dm.is_a(part, sentez_types::names::BasePart)
                    || dm.is_a(part, sentez_types::names::Terrain)
                {
                    continue;
                }
                let Some(xf) = crate::gizmo::apply::part_transform(dm, part) else {
                    continue;
                };
                let b = Bounds::from_transform(xf);
                group.push(b);
                direct |= part == id;
                if seen.insert(part) {
                    plan.ids.push(part);
                    all.push(b);
                }
            }
            if !group.is_empty() {
                plan.boxes.push(if direct {
                    group[0]
                } else {
                    Bounds::union(&group)
                });
            }
        }
        if plan.boxes.len() > 1 {
            plan.total = Some(Bounds::union(&all));
        }
        plan
    }
    pub fn paint(&self, painter: &Painter, view: &View, scene: &Scene, hover: Option<InstanceId>) {
        if let Some(part) = hover
            .filter(|id| !self.ids.contains(id))
            .and_then(|id| scene.cpu_parts().find(|p| p.id == id))
        {
            Bounds::part(part).draw(painter, view, style().selection.hover);
        }
        if let Some(b) = self.total {
            b.draw(painter, view, style().selection.aggregate);
        }
        for b in &self.boxes {
            b.draw(painter, view, 1.);
        }
    }
}
#[test]
fn invisible_parts_keep_their_outline() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.get_service(sentez_types::names::Workspace).unwrap();
    let m = dm.create(sentez_types::names::Model).unwrap();
    dm.set_parent(m, Some(ws)).unwrap();
    let ids: [_; 3] = std::array::from_fn(|_| {
        let id = dm.create(sentez_types::names::Part).unwrap();
        dm.set_parent(id, Some(m)).unwrap();
        id
    });
    dm.set_property(
        ids[2],
        sentez_types::names::Transparency,
        sentez_types::Variant::Float(1.),
    )
    .unwrap();
    let scene = sentez_render::extract(&dm);
    assert!(!scene.cpu_parts().any(|part| part.id == ids[2]));
    assert_eq!(Plan::new(&dm, &ids[2..]).ids, [ids[2]]);
    assert_eq!(Plan::new(&dm, &[m, ids[2]]).ids.len(), 3);
    let model = Plan::new(&dm, &[m]);
    assert_eq!(model.boxes.len(), 1);
    assert_eq!(model.ids.len(), 3);
    assert!(model.total.is_none());
    let parts = Plan::new(&dm, &ids);
    assert_eq!(parts.boxes.len(), 3);
    assert!(parts.total.is_some());
    dm.set_parent(m, None).unwrap();
    assert!(Plan::new(&dm, &ids).ids.is_empty());
}

#[test]
fn silhouette_omits_rear_and_interior_edges() {
    let b = Bounds {
        center: Vec3::ZERO,
        axes: Mat3::IDENTITY,
        half: Vec3::ONE,
    };
    for (eye, count) in [(Vec3::Z * 6., 4), (Vec3::splat(6.), 6)] {
        let camera = sentez_render::Camera {
            eye,
            yaw: 0.,
            pitch: 0.,
            ..Default::default()
        };
        let view = View {
            camera: &camera,
            rect: egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800., 600.)),
        };
        assert_eq!(b.silhouette(&view).count(), count);
    }
}

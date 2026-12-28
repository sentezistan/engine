//! Editor markers and local-space editing of attachment hierarchies.
use super::View;
use crate::{config, session::EditorSession};
use sentez_render::camera::Ray;
use sentez_types::glam::Vec3;
mod paint;
use sentez_dom::DataModel;
use sentez_types::{names as n, CFrame, InstanceId, Variant};

type Frames = std::collections::HashMap<InstanceId, CFrame>;
#[derive(Default)]
pub(super) struct Poses(std::collections::HashMap<InstanceId, Frames>);
impl Poses {
    pub(super) fn resolve(
        &mut self,
        dm: &DataModel,
        id: InstanceId,
        assets: Option<&std::path::Path>,
    ) -> Option<CFrame> {
        let mut offset = CFrame::IDENTITY;
        let mut at = id;
        while dm.is_a(at, n::Attachment) {
            if dm.is_a(at, n::Bone) {
                if let Some(mesh) = std::iter::successors(dm.parent(at), |&p| dm.parent(p))
                    .find(|&p| dm.is_a(p, n::BasePart))
                    .filter(|&p| dm.is_a(p, n::MeshPart))
                {
                    let frames = self.0.entry(mesh).or_insert_with(|| {
                        sentez_render::bone_frames(dm, mesh, assets).unwrap_or_default()
                    });
                    if let Some(cf) = frames.get(&at) {
                        return Some(cf.mul_cframe(offset));
                    }
                }
            }
            offset = sentez_dom::attachment::local(dm, at, true)?.mul_cframe(offset);
            let Some(parent) = dm.parent(at) else { break };
            at = parent;
        }
        sentez_dom::attachment::world(dm, id, true)
    }
}
pub(super) fn write(
    dm: &mut DataModel,
    id: InstanceId,
    target: CFrame,
    poses: &mut Poses,
    assets: Option<&std::path::Path>,
) {
    let Some(current) = poses.resolve(dm, id, assets) else {
        return;
    };
    let Some(old) = sentez_dom::attachment::local(dm, id, true) else {
        return;
    };
    let mut updated = old.mul_cframe(current.inverse().mul_cframe(target));
    if dm.is_a(id, n::Bone) {
        if let Some(delta) = dm.property(id, n::Transform).and_then(|v| v.as_cframe()) {
            updated = updated.mul_cframe(delta.inverse());
        }
    }
    let _ = dm.set_property(id, n::CFrame, Variant::CFrame(updated));
}

struct Marker {
    id: InstanceId,
    frame: CFrame,
    selected: bool,
    axes: bool,
    bone: bool,
    children: Vec<Vec3>,
}

#[derive(Default)]
pub struct Markers {
    revision: Option<u64>,
    ids: Vec<InstanceId>,
    visible: Vec<Marker>,
}

impl Markers {
    pub fn prepare(&mut self, s: &EditorSession, details: bool) {
        let dm = s.dm.borrow();
        if self.revision != Some(dm.revision()) {
            if self
                .revision
                .and_then(|r| dm.property_changes_since(r))
                .is_none()
            {
                self.ids.clear();
                if let Some(ws) = dm.find_service(n::Workspace) {
                    self.ids.extend(
                        dm.descendants(ws)
                            .into_iter()
                            .filter(|&id| dm.is_a(id, n::Attachment)),
                    );
                }
            }
            self.revision = Some(dm.revision());
        }
        self.visible.clear();
        if self.ids.is_empty() {
            return;
        }
        let selection: std::collections::HashSet<_> = s.selection.iter().copied().collect();
        let mut frames = std::collections::HashMap::new();
        let assets = s.path.as_deref().map(sentez_project::pack::assets_beside);
        let mut poses = Poses::default();
        let mut resolve = |id| {
            *frames
                .entry(id)
                .or_insert_with(|| poses.resolve(&dm, id, assets.as_deref()))
        };
        for &id in &self.ids {
            let bone = dm.is_a(id, n::Bone);
            let selected = selection.contains(&id);
            let inherited = bone
                && !selection.is_empty()
                && std::iter::successors(dm.parent(id), |&p| dm.parent(p))
                    .any(|p| selection.contains(&p));
            if !(details
                || selected
                || inherited
                || matches!(dm.property(id, n::Visible), Some(Variant::Bool(true))))
            {
                continue;
            }
            let Some(frame) = resolve(id) else { continue };
            let mut children = Vec::new();
            if bone {
                for &child in dm.children(id) {
                    if dm.is_a(child, n::Bone) {
                        if let Some(cf) = resolve(child) {
                            children.push(cf.position.to_glam());
                        }
                    }
                }
            }
            self.visible.push(Marker {
                id,
                frame,
                bone,
                children,
                selected,
                axes: selected || (!bone && details),
            });
        }
    }

    pub fn pick(&self, ray: Ray) -> Option<InstanceId> {
        let style = &config::gizmo().joints;
        let mut nearest = f32::INFINITY;
        let mut hit = None;
        for marker in &self.visible {
            let center = marker.frame.position.to_glam();
            let radius = if marker.bone {
                style.pick_joint
            } else {
                style.pick_attachment
            };
            let mut test = |p: Vec3, r: f32| {
                let delta = p - ray.origin;
                let depth = delta.dot(ray.dir);
                let gap = r * r - (delta - depth * ray.dir).length_squared();
                if depth > 0. && gap >= 0. && depth - gap.sqrt() < nearest {
                    nearest = depth - gap.sqrt();
                    hit = Some(marker.id);
                }
            };
            test(center, radius);
            for &end in &marker.children {
                let axis = end - center;
                let across = axis - ray.dir * axis.dot(ray.dir);
                let len = across.length_squared();
                if len > f32::EPSILON {
                    let fraction = ((ray.origin - center).dot(across) / len).clamp(0., 1.);
                    test(center + axis * fraction, style.pick_link);
                }
            }
        }
        hit
    }
}

/// A marker drag stays on the camera-facing plane through the grabbed joint.
pub struct JointDrag {
    start: Vec<super::drag::Start>,
    anchor: Vec3,
    normal: Vec3,
    grab: Vec3,
}

fn intersection(ray: Ray, anchor: Vec3, normal: Vec3) -> Option<Vec3> {
    let denominator = normal.dot(ray.dir);
    if denominator.abs() <= f32::EPSILON {
        return None;
    }
    let t = normal.dot(anchor - ray.origin) / denominator;
    (t > 0.).then_some(ray.origin + t * ray.dir)
}

impl JointDrag {
    pub fn begin(s: &EditorSession, id: InstanceId, view: &View, pos: egui::Pos2) -> Option<Self> {
        let assets = s.path.as_deref().map(sentez_project::pack::assets_beside);
        let anchor = Poses::default()
            .resolve(&s.dm.borrow(), id, assets.as_deref())?
            .position
            .to_glam();
        let normal = view.camera.forward();
        let grab = intersection(view.ray(pos), anchor, normal)?;
        let start = super::apply::selected_starts(s);
        Some(Self {
            start,
            anchor,
            normal,
            grab,
        })
    }

    pub fn update(
        &self,
        s: &mut EditorSession,
        view: &View,
        pos: egui::Pos2,
        shift: bool,
        serial: u64,
    ) {
        let Some(point) = intersection(view.ray(pos), self.anchor, self.normal) else {
            return;
        };
        let mut delta = point - self.grab;
        if !shift {
            delta = Vec3::from_array(delta.to_array().map(|v| s.snap.translation(v)));
        }
        let updates: Vec<_> = self
            .start
            .iter()
            .map(|a| super::drag::Update {
                id: a.id,
                position: a.xf.position + delta,
                rotation: a.xf.rotation,
                size: a.xf.size,
            })
            .collect();
        super::apply::write_updates(s, super::Tool::Move, serial, &updates);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world(dm: &DataModel, id: InstanceId) -> Option<CFrame> {
        sentez_dom::attachment::world(dm, id, true)
    }
    fn write(dm: &mut DataModel, id: InstanceId, target: CFrame) {
        super::write(dm, id, target, &mut Poses::default(), None)
    }
    use sentez_types::Vector3;

    #[test]
    fn details_selection_and_link_picking() {
        let mut s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let ws = dm.get_service(n::Workspace).unwrap();
        let part = dm.create(n::Part).unwrap();
        let point = dm.create(n::Attachment).unwrap();
        let bone = dm.create(n::Bone).unwrap();
        let tip = dm.create(n::Bone).unwrap();
        for (id, parent) in [(part, ws), (point, part), (bone, part), (tip, bone)] {
            dm.set_parent(id, Some(parent)).unwrap();
            dm.set_property(id, n::CFrame, Variant::CFrame(CFrame::IDENTITY))
                .unwrap();
        }
        dm.set_property(
            tip,
            n::CFrame,
            Variant::CFrame(CFrame::from_position(Vector3::new(4., 0., 0.))),
        )
        .unwrap();
        dm.set_property(point, n::Visible, Variant::Bool(false))
            .unwrap();
        drop(dm);
        let mut m = Markers::default();
        s.select(part, false);
        m.prepare(&s, false);
        assert!(m.visible.iter().all(|x| x.id != point));
        assert_eq!(
            m.pick(Ray {
                origin: Vec3::new(2., 0., 4.),
                dir: -Vec3::Z
            }),
            Some(bone)
        );
        m.prepare(&s, true);
        assert!(m.visible.iter().any(|x| x.id == point && x.axes));
    }

    #[test]
    fn rotated_host_converts_world_moves_to_local_space() {
        let s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let part = dm.create(n::Part).unwrap();
        let point = dm.create(n::Attachment).unwrap();
        dm.set_parent(point, Some(part)).unwrap();
        let host = CFrame::from_euler_angles_xyz(0., std::f32::consts::FRAC_PI_2, 0.);
        dm.set_property(part, n::CFrame, Variant::CFrame(host))
            .unwrap();
        let target = CFrame::from_position(Vector3::new(3., 4., 5.));
        write(&mut dm, point, target);
        assert!((world(&dm, point).unwrap().position - target.position).magnitude() < 1e-5);
        assert_eq!(world(&dm, part), Some(host));
    }
    #[test]
    fn editing_nested_joint_preserves_parent_and_pose() {
        let s = EditorSession::new();
        let mut dm = s.dm.borrow_mut();
        let part = dm.create(n::Part).unwrap();
        let bone = dm.create(n::Bone).unwrap();
        let point = dm.create(n::Attachment).unwrap();
        dm.set_parent(bone, Some(part)).unwrap();
        dm.set_parent(point, Some(bone)).unwrap();
        let offset = CFrame::from_position(Vector3::new(2., 0., 0.));
        dm.set_property(bone, n::Transform, Variant::CFrame(offset))
            .unwrap();
        write(&mut dm, bone, offset);
        write(&mut dm, point, CFrame::IDENTITY);
        assert_eq!(world(&dm, bone), Some(offset));
        assert_eq!(world(&dm, point), Some(CFrame::IDENTITY));
        assert_eq!(
            dm.property(bone, n::Transform),
            Some(Variant::CFrame(offset))
        );
    }
}

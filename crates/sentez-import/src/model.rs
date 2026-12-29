//! Importer-neutral model: node tree, meshes, materials, skins and animation clips.

use glam::{Mat4, Quat, Vec3, Vec4};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trs {
    pub translation: Vec3,
    pub rotation: Quat,
    pub scale: Vec3,
}

impl Trs {
    pub const IDENTITY: Trs = Trs {
        translation: Vec3::ZERO,
        rotation: Quat::IDENTITY,
        scale: Vec3::ONE,
    };

    pub fn matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }
}

#[derive(Debug, Clone)]
pub struct ImportedNode {
    pub name: String,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
    pub local: Trs,
    pub mesh: Option<usize>,
    pub skin: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct Primitive {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
    pub joints: Vec<[u16; 4]>,
    pub weights: Vec<[f32; 4]>,
    pub material: Option<usize>,
}

impl Primitive {
    pub fn is_skinned(&self) -> bool {
        !self.joints.is_empty() && self.joints.len() == self.positions.len()
    }
}

#[derive(Debug, Clone, Default)]
pub struct MeshData {
    pub name: String,
    pub primitives: Vec<Primitive>,
}

#[derive(Debug, Clone)]
pub struct Material {
    pub name: String,
    pub base_color: [f32; 4],
    pub base_color_texture: Option<usize>,
    pub normal_texture: Option<usize>,
    pub metallic_roughness_texture: Option<usize>,
    pub metallic: f32,
    pub roughness: f32,
}

/// An encoded image (PNG/JPEG) kept as bytes; decoding is the consumer's job.
#[derive(Debug, Clone)]
pub struct Texture {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
pub struct Skin {
    pub name: String,
    pub joints: Vec<usize>,
    pub inverse_bind: Vec<Mat4>,
    pub skeleton_root: Option<usize>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelProperty {
    Translation,
    Rotation,
    Scale,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Step,
    Linear,
    CubicSpline,
}

/// Keyframes for one node property. Translation and scale use `xyz`; rotation uses `xyzw`.
/// For `CubicSpline` each key stores `[in_tangent, value, out_tangent]`.
#[derive(Debug, Clone)]
pub struct Channel {
    pub node: usize,
    pub property: ChannelProperty,
    pub interpolation: Interpolation,
    pub times: Vec<f32>,
    pub values: Vec<Vec4>,
}

impl Channel {
    pub fn sample(&self, time: f32) -> Option<Vec4> {
        let n = self.times.len();
        if n == 0 {
            return None;
        }
        let stride = if self.interpolation == Interpolation::CubicSpline {
            3
        } else {
            1
        };
        let value = |k: usize| self.values[k * stride + stride / 2];
        if time <= self.times[0] {
            return Some(value(0));
        }
        if time >= self.times[n - 1] {
            return Some(value(n - 1));
        }
        let hi = self.times.partition_point(|t| *t <= time);
        let lo = hi - 1;
        let span = self.times[hi] - self.times[lo];
        let t = if span > 0.0 {
            (time - self.times[lo]) / span
        } else {
            0.0
        };
        let (a, b) = (value(lo), value(hi));
        Some(match self.interpolation {
            Interpolation::Step => a,
            Interpolation::Linear => self.lerp(a, b, t),
            Interpolation::CubicSpline => {
                let (out_a, in_b) = (self.values[lo * 3 + 2], self.values[hi * 3]);
                let (t2, t3) = (t * t, t * t * t);
                let r = a * (2.0 * t3 - 3.0 * t2 + 1.0)
                    + out_a * span * (t3 - 2.0 * t2 + t)
                    + b * (-2.0 * t3 + 3.0 * t2)
                    + in_b * span * (t3 - t2);
                if self.property == ChannelProperty::Rotation {
                    r.normalize()
                } else {
                    r
                }
            }
        })
    }

    fn lerp(&self, a: Vec4, b: Vec4, t: f32) -> Vec4 {
        if self.property == ChannelProperty::Rotation {
            Quat::from_vec4(a).slerp(Quat::from_vec4(b), t).into()
        } else {
            a.lerp(b, t)
        }
    }
}

#[derive(Debug, Clone)]
pub struct Clip {
    pub name: String,
    pub duration: f32,
    pub channels: Vec<Channel>,
}

#[derive(Debug, Clone, Default)]
pub struct ImportedModel {
    pub name: String,
    pub nodes: Vec<ImportedNode>,
    pub roots: Vec<usize>,
    pub meshes: Vec<MeshData>,
    pub materials: Vec<Material>,
    pub textures: Vec<Texture>,
    pub skins: Vec<Skin>,
    pub clips: Vec<Clip>,
}

impl ImportedModel {
    pub fn world_matrix(&self, node: usize) -> Mat4 {
        let mut m = self.nodes[node].local.matrix();
        let mut cur = self.nodes[node].parent;
        while let Some(p) = cur {
            m = self.nodes[p].local.matrix() * m;
            cur = self.nodes[p].parent;
        }
        m
    }

    pub fn vertex_count(&self) -> usize {
        self.meshes
            .iter()
            .flat_map(|m| &m.primitives)
            .map(|p| p.positions.len())
            .sum()
    }

    pub fn find_node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }

    pub fn clip(&self, name: &str) -> Option<&Clip> {
        self.clips.iter().find(|c| c.name == name)
    }

    /// Local pose of every node at `time` seconds of `clip`, starting from the rest pose.
    pub fn pose(&self, clip: &Clip, time: f32) -> Vec<Trs> {
        let mut pose: Vec<Trs> = self.nodes.iter().map(|n| n.local).collect();
        for ch in &clip.channels {
            let Some(v) = ch.sample(time) else { continue };
            let t = &mut pose[ch.node];
            match ch.property {
                ChannelProperty::Translation => t.translation = v.truncate(),
                ChannelProperty::Scale => t.scale = v.truncate(),
                ChannelProperty::Rotation => t.rotation = Quat::from_vec4(v).normalize(),
            }
        }
        pose
    }

    /// Joint matrices (`world * inverse_bind`) for `skin` under a local `pose`.
    pub fn joint_matrices(&self, skin: usize, pose: &[Trs]) -> Vec<Mat4> {
        let skin = &self.skins[skin];
        let mut world = vec![None; self.nodes.len()];
        skin.joints
            .iter()
            .zip(&skin.inverse_bind)
            .map(|(&j, ibm)| self.pose_world(j, pose, &mut world) * *ibm)
            .collect()
    }

    fn pose_world(&self, node: usize, pose: &[Trs], cache: &mut Vec<Option<Mat4>>) -> Mat4 {
        if let Some(m) = cache[node] {
            return m;
        }
        let local = pose[node].matrix();
        let m = match self.nodes[node].parent {
            Some(p) => self.pose_world(p, pose, cache) * local,
            None => local,
        };
        cache[node] = Some(m);
        m
    }
}

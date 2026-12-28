//! CPU side of skinned meshes: a shareable asset built from an imported model, and the bone matrix
//! palette a pose produces. Many instances share one asset; only the palette differs.

use sentez_import::{ImportedModel, Trs};
use sentez_types::glam::{Mat4, U16Vec4, UVec3, Vec2, Vec3, Vec4};
use sentez_types::InstanceId;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub(crate) const INDICES_PER_TRIANGLE: usize =
    std::mem::size_of::<UVec3>() / std::mem::size_of::<u32>();

static NEXT_KEY: AtomicU64 = AtomicU64::new(1);

/// One vertex: four joints per vertex, colour and PBR factors from the material. The GPU byte
/// layout is produced by `gpu::skin::pack`, in the order of `gpu::skin::VERTEX_FORMATS`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SkinVertex {
    pub position: Vec3,
    pub normal: Vec3,
    pub joints: U16Vec4,
    pub weights: Vec4,
    pub color: Vec4,
    /// Roughness, metallic.
    pub pbr: Vec2,
}

#[derive(Clone, Debug)]
pub struct SkinnedAsset {
    pub key: u64,
    pub name: String,
    pub vertices: Vec<SkinVertex>,
    pub indices: Vec<u32>,
    pub bind_min: Vec3,
    pub bind_max: Vec3,
    parents: Vec<Option<usize>>,
    names: Vec<String>,
    rest: Vec<Trs>,
    joints: Vec<usize>,
    inverse_bind: Vec<Mat4>,
}

impl SkinnedAsset {
    /// Bake static scene nodes into one rigid draw shared by all instances.
    pub(crate) fn rigid(model: &ImportedModel, limit: usize) -> Option<Self> {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for (i, node) in model.nodes.iter().enumerate() {
            let Some(mesh) = node.mesh else { continue };
            let world = model.world_matrix(i);
            let det = world.determinant();
            if det == 0.0 || !det.is_finite() {
                return None;
            }
            let normal_matrix = world.inverse().transpose();
            for prim in &model.meshes.get(mesh)?.primitives {
                if vertices.len().checked_add(prim.positions.len())? > limit {
                    return None;
                }
                let base = u32::try_from(vertices.len()).ok()?;
                let (color, pbr) = match prim.material.and_then(|m| model.materials.get(m)) {
                    Some(m) => (Vec4::from(m.base_color), Vec2::new(m.roughness, m.metallic)),
                    None => (Vec4::ONE, Vec2::X),
                };
                vertices.reserve(prim.positions.len());
                for (j, p) in prim.positions.iter().enumerate() {
                    let position = world.transform_point3(Vec3::from(*p));
                    if !position.is_finite() {
                        return None;
                    }
                    lo = lo.min(position);
                    hi = hi.max(position);
                    let normal = prim.normals.get(j).map_or(Vec3::Y, |v| {
                        normal_matrix
                            .transform_vector3(Vec3::from(*v))
                            .normalize_or_zero()
                    });
                    vertices.push(SkinVertex {
                        position,
                        normal,
                        joints: U16Vec4::ZERO,
                        weights: Vec4::X,
                        color,
                        pbr,
                    });
                }
                let start = indices.len();
                indices.extend(prim.indices.iter().map(|i| i + base));
                if det < 0.0 {
                    for tri in indices[start..].as_chunks_mut::<INDICES_PER_TRIANGLE>().0 {
                        tri.swap(1, 2)
                    }
                }
            }
        }
        if indices.is_empty() || !(hi - lo).is_finite() {
            return None;
        }
        let center = lo + (hi - lo) / 2.0;
        for v in &mut vertices {
            v.position -= center;
        }
        Some(Self {
            key: NEXT_KEY.fetch_add(1, Ordering::Relaxed),
            name: model.name.clone(),
            vertices,
            indices,
            bind_min: lo - center,
            bind_max: hi - center,
            parents: vec![None],
            names: vec![String::new()],
            rest: vec![Trs::IDENTITY],
            joints: vec![0],
            inverse_bind: vec![Mat4::IDENTITY],
        })
    }

    /// Merges every primitive of the mesh that `model.skins[skin]` deforms into one vertex stream.
    pub fn from_model(model: &ImportedModel, skin: usize) -> Result<Self, String> {
        let s = model
            .skins
            .get(skin)
            .ok_or_else(|| format!("model has no skin {skin}"))?;
        let mesh_index = model
            .nodes
            .iter()
            .find(|n| n.skin == Some(skin))
            .and_then(|n| n.mesh)
            .ok_or_else(|| format!("no mesh node uses skin \"{}\"", s.name))?;
        let mesh = &model.meshes[mesh_index];
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        for prim in &mesh.primitives {
            if !prim.is_skinned() {
                return Err(format!(
                    "mesh \"{}\" has a primitive without joints and weights",
                    mesh.name
                ));
            }
            let (color, pbr) = match prim.material.and_then(|m| model.materials.get(m)) {
                Some(m) => (Vec4::from(m.base_color), Vec2::new(m.roughness, m.metallic)),
                None => (Vec4::ONE, Vec2::new(1.0, 0.0)),
            };
            let base = vertices.len() as u32;
            for i in 0..prim.positions.len() {
                let mut weights = Vec4::from(prim.weights[i]);
                let sum = weights.element_sum();
                weights = if sum > f32::EPSILON {
                    weights / sum
                } else {
                    Vec4::X
                };
                vertices.push(SkinVertex {
                    position: Vec3::from(prim.positions[i]),
                    normal: prim.normals.get(i).map_or(Vec3::Y, |n| Vec3::from(*n)),
                    joints: U16Vec4::from(prim.joints[i]),
                    weights,
                    color,
                    pbr,
                });
            }
            indices.extend(prim.indices.iter().map(|i| i + base));
        }
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        for v in &vertices {
            lo = lo.min(v.position);
            hi = hi.max(v.position);
        }
        Ok(Self {
            key: NEXT_KEY.fetch_add(1, Ordering::Relaxed),
            name: model.name.clone(),
            vertices,
            indices,
            bind_min: lo,
            bind_max: hi,
            parents: model.nodes.iter().map(|n| n.parent).collect(),
            names: model.nodes.iter().map(|n| n.name.clone()).collect(),
            rest: model.nodes.iter().map(|n| n.local).collect(),
            joints: s.joints.clone(),
            inverse_bind: s.inverse_bind.clone(),
        })
    }

    pub fn triangle_count(&self) -> u32 {
        (self.indices.len() / INDICES_PER_TRIANGLE) as u32
    }

    pub fn joint_count(&self) -> usize {
        self.joints.len()
    }

    /// Local transforms of every node in the bind pose.
    pub fn rest_locals(&self) -> &[Trs] {
        &self.rest
    }

    pub fn node_index(&self, name: &str) -> Option<usize> {
        self.names.iter().position(|n| n == name)
    }

    /// Joint matrices `root * jointWorld * inverseBind`, one per skin joint, from per-node locals.
    pub fn palette(&self, root: Mat4, locals: &[Trs]) -> Vec<Mat4> {
        let mut world: Vec<Option<Mat4>> = vec![None; self.parents.len()];
        self.joints
            .iter()
            .zip(&self.inverse_bind)
            .map(|(&node, ibm)| root * self.world_of(node, locals, &mut world) * *ibm)
            .collect()
    }

    /// Model-space matrix of one node for the given locals.
    pub fn node_world(&self, node: usize, locals: &[Trs]) -> Mat4 {
        self.world_of(node, locals, &mut vec![None; self.parents.len()])
    }

    pub(crate) fn world_of(&self, node: usize, locals: &[Trs], memo: &mut [Option<Mat4>]) -> Mat4 {
        if let Some(m) = memo[node] {
            return m;
        }
        let local = locals[node].matrix();
        let m = match self.parents[node] {
            Some(p) => self.world_of(p, locals, memo) * local,
            None => local,
        };
        memo[node] = Some(m);
        m
    }

    /// Conservative world AABB: a skinned vertex is a convex blend of the bind box moved by each
    /// joint matrix, so the union of those boxes encloses it.
    pub fn bounds(&self, palette: &[Mat4]) -> (Vec3, Vec3) {
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let (a, b) = (self.bind_min, self.bind_max);
        for m in palette {
            for x in [a.x, b.x] {
                for y in [a.y, b.y] {
                    for z in [a.z, b.z] {
                        let w = m.transform_point3(Vec3::new(x, y, z));
                        lo = lo.min(w);
                        hi = hi.max(w);
                    }
                }
            }
        }
        (lo, hi)
    }
}

/// One posed instance of a shared asset.
#[derive(Clone, Debug)]
pub struct SkinnedDraw {
    pub tint: Vec3,
    pub opacity: f32,
    pub id: InstanceId,
    pub asset: Arc<SkinnedAsset>,
    pub palette: Vec<Mat4>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_import::{FormatRegistry, ImportContext};

    fn asset() -> SkinnedAsset {
        let bytes = std::fs::read(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../data/characters/default/UAL1_Standard.glb"
        ))
        .unwrap();
        let model = FormatRegistry::embedded()
            .import("UAL1_Standard.glb", &bytes, &ImportContext::default())
            .unwrap();
        SkinnedAsset::from_model(&model, 0).unwrap()
    }

    #[test]
    fn mannequin_asset_has_65_joints_and_normalised_weights() {
        let a = asset();
        assert_eq!(a.joint_count(), 65);
        assert!(a.vertices.len() > 1000 && a.indices.len().is_multiple_of(3));
        for v in &a.vertices {
            assert!((v.weights.element_sum() - 1.0).abs() < 1e-4);
            assert!(v.joints.to_array().iter().all(|j| (*j as usize) < 65));
        }
        assert!(a.indices.iter().all(|i| (*i as usize) < a.vertices.len()));
    }

    #[test]
    fn rest_palette_is_the_root_transform() {
        let a = asset();
        let root = Mat4::from_translation(Vec3::new(3.0, 1.0, -2.0));
        for p in a.palette(root, a.rest_locals()) {
            let d = (p - root).abs().to_cols_array();
            assert!(d.iter().all(|x| *x < 1e-3), "bind pose must not deform");
        }
    }

    #[test]
    fn bounds_enclose_a_posed_vertex() {
        let a = asset();
        let mut locals = a.rest_locals().to_vec();
        let arm = a.node_index("upperarm_l").expect("upperarm_l");
        locals[arm].rotation *= sentez_types::glam::Quat::from_rotation_z(1.0);
        let palette = a.palette(Mat4::IDENTITY, &locals);
        let (lo, hi) = a.bounds(&palette);
        for v in &a.vertices {
            let mut p = Vec3::ZERO;
            for k in 0..4 {
                p += palette[v.joints.to_array()[k] as usize].transform_point3(v.position)
                    * v.weights.to_array()[k];
            }
            assert!(p.cmpge(lo - Vec3::splat(1e-3)).all() && p.cmple(hi + Vec3::splat(1e-3)).all());
        }
    }

    #[test]
    fn pick_tracks_palette_motion() {
        use crate::{camera::Ray, pick::hit_skin};
        let a = asset();
        let mut draw = SkinnedDraw {
            tint: Vec3::ONE,
            opacity: 1.,
            id: InstanceId(1),
            palette: vec![Mat4::IDENTITY; a.joint_count()],
            asset: Arc::new(a),
        };
        let tri = &draw.asset.indices[..3];
        let point = |i: usize| draw.asset.vertices[tri[i] as usize].position;
        let center = (point(0) + point(1) + point(2)) / 3.;
        let dir = (point(1) - point(0)).cross(point(2) - point(0)).normalize();
        let ray = Ray {
            origin: center - dir,
            dir,
        };
        assert!(hit_skin(&draw, ray).is_some());
        let shift = dir.any_orthonormal_vector() * 100.;
        draw.palette.fill(Mat4::from_translation(shift));
        assert!(hit_skin(&draw, ray).is_none());
        assert!(hit_skin(
            &draw,
            Ray {
                origin: ray.origin + shift,
                dir
            }
        )
        .is_some());
    }
}

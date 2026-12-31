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

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MeshMaps {
    pub color: Option<usize>,
    pub normal: Option<usize>,
    pub metallic_roughness: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PbrOverrides {
    pub normal: Option<String>,
    pub roughness: Option<String>,
    pub metalness: Option<String>,
}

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
    pub uv: Vec2,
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
    nodes: std::collections::HashMap<String, usize>,
    pub surfaces: Vec<(std::ops::Range<u32>, MeshMaps)>,
    pub images: std::collections::HashMap<usize, image::RgbaImage>,
    pub rigid: bool,
    pub(crate) tree: Option<crate::pick::Tree>,
    rest: Vec<Trs>,
    joints: Vec<usize>,
    inverse_bind: Vec<Mat4>,
}

impl SkinnedAsset {
    pub(crate) fn bytes(&self) -> usize {
        self.tree.as_ref().map_or(0, |t| t.bytes())
            + std::mem::size_of_val(self.vertices.as_slice())
            + std::mem::size_of_val(self.indices.as_slice())
            + self
                .images
                .values()
                .map(|i| i.as_raw().len())
                .sum::<usize>()
    }
    pub(crate) fn scene(
        model: &ImportedModel,
        limits: &sentez_import::Limits,
    ) -> Result<Self, String> {
        Self::assemble(model, None, limits)
    }

    /// Load the selected skin for the embedded character and animation tools.
    pub fn from_model(model: &ImportedModel, skin: usize) -> Result<Self, String> {
        Self::assemble(
            model,
            Some(skin),
            &sentez_import::FormatRegistry::embedded().limits,
        )
    }

    fn assemble(
        model: &ImportedModel,
        filter: Option<usize>,
        limits: &sentez_import::Limits,
    ) -> Result<Self, String> {
        let invalid = || sentez_types::text::get("studio_assets.invalid_mesh").to_owned();
        let mut active = vec![false; model.nodes.len()];
        let mut pending = model.roots.clone();
        while let Some(index) = pending.pop() {
            if !std::mem::replace(&mut active[index], true) {
                pending.extend_from_slice(&model.nodes[index].children);
            }
        }
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let mut surfaces: Vec<(std::ops::Range<u32>, MeshMaps)> = Vec::new();
        let mut images = std::collections::HashMap::new();
        let mut image_bytes = 0usize;
        let mut joints = Vec::new();
        let mut inverse_bind = Vec::new();
        let mut offsets = std::collections::HashMap::new();
        let mut nodes = std::collections::HashMap::new();
        let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
        let rigid = !model
            .nodes
            .iter()
            .enumerate()
            .any(|(i, n)| active[i] && n.skin.is_some() && n.mesh.is_some());
        for (i, node) in model.nodes.iter().enumerate() {
            if !rigid {
                nodes.entry(node.name.clone()).or_insert(i);
            }
            let Some(mesh) = node.mesh else { continue };
            if !active[i] || filter.is_some_and(|s| node.skin != Some(s)) {
                continue;
            }
            let world = if rigid {
                model.world_matrix(i)
            } else {
                Mat4::IDENTITY
            };
            let det = world.determinant();
            // A collapsed instance has no triangles, but its mesh may also have visible instances.
            if world.x_axis.truncate() == Vec3::ZERO
                && world.y_axis.truncate() == Vec3::ZERO
                && world.z_axis.truncate() == Vec3::ZERO
            {
                continue;
            }
            if det == 0. || !det.is_finite() {
                return Err(invalid());
            }
            let normals = world.inverse().transpose();
            let offset = if let Some(skin) = node.skin {
                *offsets.entry(skin).or_insert_with(|| {
                    let start = joints.len();
                    joints.extend_from_slice(&model.skins[skin].joints);
                    inverse_bind.extend_from_slice(&model.skins[skin].inverse_bind);
                    start
                })
            } else if rigid {
                0
            } else {
                joints.push(i);
                inverse_bind.push(Mat4::IDENTITY);
                joints.len() - 1
            };
            if joints.len() > usize::from(u16::MAX) {
                return Err(invalid());
            }
            for prim in &model.meshes[mesh].primitives {
                if prim.indices.is_empty() {
                    continue;
                }
                if vertices.len().saturating_add(prim.positions.len()) > limits.max_vertices
                    || indices.len().saturating_add(prim.indices.len()) > limits.index_limit()
                {
                    return Err(invalid());
                }
                let base = vertices.len() as u32;
                let material = prim.material.and_then(|m| model.materials.get(m));
                let (color, pbr) = material.map_or((Vec4::ONE, Vec2::X), |m| {
                    (Vec4::from(m.base_color), Vec2::new(m.roughness, m.metallic))
                });
                let texture =
                    material
                        .filter(|_| !prim.uvs.is_empty())
                        .map_or_else(MeshMaps::default, |m| MeshMaps {
                            color: m.base_color_texture,
                            normal: m.normal_texture,
                            metallic_roughness: m.metallic_roughness_texture,
                        });
                for index in [texture.color, texture.normal, texture.metallic_roughness]
                    .into_iter()
                    .flatten()
                {
                    if let std::collections::hash_map::Entry::Vacant(entry) = images.entry(index) {
                        let bytes = &model.textures.get(index).ok_or_else(invalid)?.bytes;
                        let reader = image::ImageReader::new(std::io::Cursor::new(bytes))
                            .with_guessed_format()
                            .map_err(|e| e.to_string())?;
                        let (w, h) = reader.into_dimensions().map_err(|e| e.to_string())?;
                        image_bytes = image_bytes.saturating_add(
                            (w as usize)
                                .saturating_mul(h as usize)
                                .saturating_mul(std::mem::size_of::<u32>()),
                        );
                        if image_bytes > limits.max_file_bytes {
                            return Err(sentez_import::ImportError::LimitExceeded {
                                what: sentez_types::text::get("studio_assets.decoded_bytes"),
                                count: image_bytes,
                                limit: limits.max_file_bytes,
                            }
                            .to_string());
                        }
                        entry.insert(
                            image::load_from_memory(bytes)
                                .map_err(|e| e.to_string())?
                                .into_rgba8(),
                        );
                    }
                }
                vertices.reserve(prim.positions.len());
                for (j, p) in prim.positions.iter().enumerate() {
                    let position = world.transform_point3(Vec3::from(*p));
                    if !position.is_finite() {
                        return Err(invalid());
                    }
                    lo = lo.min(position);
                    hi = hi.max(position);
                    let normal = normals
                        .transform_vector3(Vec3::from(prim.normals[j]))
                        .normalize_or_zero();
                    let (indices, weights) = if node.skin.is_some() {
                        let src = prim.joints.get(j).ok_or_else(invalid)?;
                        let weights = Vec4::from(*prim.weights.get(j).ok_or_else(invalid)?);
                        let total = weights.element_sum();
                        if !total.is_finite() {
                            return Err(invalid());
                        }
                        (
                            U16Vec4::from(src.map(|v| v + offset as u16)),
                            if total > f32::EPSILON {
                                weights / total
                            } else {
                                Vec4::X
                            },
                        )
                    } else {
                        (U16Vec4::splat(offset as u16), Vec4::X)
                    };
                    let uv = prim.uvs.get(j).copied().map(Vec2::from).unwrap_or_default();
                    vertices.push(SkinVertex {
                        position,
                        normal,
                        joints: indices,
                        weights,
                        color,
                        pbr,
                        uv,
                    });
                }
                let start = indices.len();
                indices.extend(prim.indices.iter().map(|i| *i + base));
                if det < 0. {
                    for tri in indices[start..].as_chunks_mut::<INDICES_PER_TRIANGLE>().0 {
                        tri.swap(1, 2)
                    }
                }
                let end = indices.len() as u32;
                match surfaces.last_mut() {
                    Some((range, previous)) if *previous == texture => range.end = end,
                    _ => surfaces.push((start as u32..end, texture)),
                }
            }
        }
        if indices.is_empty() {
            return Err(sentez_types::text::get("studio_assets.no_triangles").to_owned());
        }
        if !(hi - lo).is_finite() {
            return Err(invalid());
        }
        let (parents, rest) = if rigid {
            let center = lo + (hi - lo) / 2.;
            for v in &mut vertices {
                v.position -= center;
            }
            lo -= center;
            hi -= center;
            joints.push(0);
            inverse_bind.push(Mat4::IDENTITY);
            (vec![None], vec![Trs::IDENTITY])
        } else {
            (
                model.nodes.iter().map(|n| n.parent).collect(),
                model.nodes.iter().map(|n| n.local).collect(),
            )
        };
        Ok(Self {
            key: NEXT_KEY.fetch_add(1, Ordering::Relaxed),
            name: model.name.clone(),
            tree: rigid.then(|| crate::pick::Tree::build(&vertices, &indices)),
            vertices,
            indices,
            bind_min: lo,
            bind_max: hi,
            parents,
            nodes,
            rest,
            joints,
            inverse_bind,
            surfaces,
            images,
            rigid,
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
        self.nodes.get(name).copied()
    }

    /// Joint matrices `root * jointWorld * inverseBind`, one per skin joint, from per-node locals.
    pub fn palette(&self, root: Mat4, locals: &[Trs]) -> Vec<Mat4> {
        if self.rigid {
            return vec![root];
        }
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

/// Rigid draws keep their world transform inline. Only animated draws allocate joint arrays.
#[derive(Clone, Debug)]
pub enum DrawTransform {
    Rigid(Mat4),
    Joints(Vec<Mat4>),
}
impl std::ops::Deref for DrawTransform {
    type Target = [Mat4];
    fn deref(&self) -> &Self::Target {
        match self {
            Self::Rigid(root) => std::slice::from_ref(root),
            Self::Joints(joints) => joints,
        }
    }
}
impl std::ops::DerefMut for DrawTransform {
    fn deref_mut(&mut self) -> &mut Self::Target {
        match self {
            Self::Rigid(root) => std::slice::from_mut(root),
            Self::Joints(joints) => joints,
        }
    }
}
#[derive(Clone, Debug)]
pub struct SkinnedDraw {
    pub pbr_maps: PbrOverrides,
    pub color_map: Option<String>,
    pub tint: Vec3,
    pub opacity: f32,
    pub cast_shadow: bool,
    pub double_sided: bool,
    pub id: InstanceId,
    pub asset: Arc<SkinnedAsset>,
    pub palette: DrawTransform,
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_import::{FormatRegistry, ImportContext};

    #[test]
    fn active_scene_includes_all_mesh_instances() {
        let registry = sentez_import::FormatRegistry::embedded();
        let mut m = registry
            .import(
                "part.obj",
                b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n",
                &Default::default(),
            )
            .unwrap();
        let mut second = m.nodes[0].clone();
        second.local.translation = Vec3::X;
        m.nodes.push(second);
        assert_eq!(
            SkinnedAsset::scene(&m, &registry.limits)
                .unwrap()
                .triangle_count(),
            1
        );
        m.roots.push(1);
        let a = SkinnedAsset::scene(&m, &registry.limits).unwrap();
        assert_eq!(a.triangle_count(), 2);
        assert_eq!(a.surfaces[0].0, 0..6);
        m.nodes[1].local.scale = Vec3::ZERO;
        assert_eq!(
            SkinnedAsset::scene(&m, &registry.limits)
                .unwrap()
                .triangle_count(),
            1
        );
        m.nodes[0].local.scale = Vec3::ZERO;
        assert!(SkinnedAsset::scene(&m, &registry.limits).is_err());
    }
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
            pbr_maps: Default::default(),
            color_map: None,
            tint: Vec3::ONE,
            opacity: 1.,
            cast_shadow: true,
            double_sided: true,
            id: InstanceId(1),
            palette: DrawTransform::Joints(vec![Mat4::IDENTITY; a.joint_count()]),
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

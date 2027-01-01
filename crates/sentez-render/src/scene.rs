pub use crate::atmosphere::Air;
mod constraint;
mod force_field;

use sentez_dom::DataModel;
use sentez_types::glam::Vec3;
use sentez_types::{CFrame, Color3, InstanceId, Vector3};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Block,
    Ball,
    Cylinder,
    Wedge,
}

#[derive(Clone, Debug)]
pub struct DrawPart {
    pub id: InstanceId,
    pub cframe: CFrame,
    pub size: Vector3,
    pub color: Color3,
    pub transparency: f32,
    pub shape: Shape,
    pub material: String,
    pub reflectance: f32,
    pub cast_shadow: bool,
    pub pickable: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Scene {
    pub environment: Environment,
    pub global_shadows: bool,
    pub parts: Vec<DrawPart>,
    /// Boxes standing in for skinned meshes on backends that cannot skin (CPU raster).
    pub proxies: Vec<DrawPart>,
    pub skinned: Vec<crate::skinned::SkinnedDraw>,
    /// `Decal` / `Texture` quads, lowest `ZIndex` first.
    pub surfaces: Vec<crate::decal::Surface>,
    /// Direction light travels (from the sun toward the world).
    pub light_dir: Vec3,
    /// 0 at night, 1 at midday.
    pub daylight: f32,
    pub sky: Option<Vector3>,
    pub sky_settings: crate::sky::Settings,
}

#[derive(Clone, Copy, Debug)]
pub struct Environment {
    pub sunlight: f32,
    pub diffuse: f32,
    pub specular: f32,
    pub exposure_ev: f32,
    pub bloom: Option<Bloom>,
    pub focus: Option<Focus>,
    pub rays: Option<SunRays>,
    pub air: Air,
    pub ambient: Vec3,
    pub outdoor: Vec3,
}

#[derive(Clone, Copy, Debug)]
pub struct SunRays {
    pub intensity: f32,
    pub spread: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Bloom {
    pub intensity: f32,
    pub size: f32,
    pub threshold: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Focus {
    pub distance: f32,
    pub radius: f32,
    pub near: f32,
    pub far: f32,
}

impl Environment {
    /// Include all lighting controls in the viewport's cached scene key.
    pub fn hash_into(&self, state: &mut impl std::hash::Hasher) {
        use std::hash::Hash;
        self.air.hash_into(state);
        for tint in [self.ambient, self.outdoor] {
            tint.to_array().map(f32::to_bits).hash(state);
        }
        [self.sunlight, self.diffuse, self.specular, self.exposure_ev]
            .map(f32::to_bits).hash(state);
        self.bloom.map(|v| [v.intensity, v.size, v.threshold].map(f32::to_bits)).hash(state);
        self.focus.map(|v| [v.distance, v.radius, v.near, v.far].map(f32::to_bits)).hash(state);
        self.rays.map(|v| [v.intensity, v.spread].map(f32::to_bits)).hash(state);
    }

    pub(crate) fn exposure(self) -> f32 {
        let limit = crate::style::style().render.exposure_limit_ev;
        self.exposure_ev.clamp(-limit, limit).exp2()
    }
}

impl Default for Environment {
    fn default() -> Self {
        Self {
            sunlight: 1.0,
            diffuse: 1.0,
            specular: 1.0,
            exposure_ev: 0.0,
            bloom: None,
            focus: None,
            rays: None,
            air: Air::Analytic,
            ambient: Vec3::ONE,
            outdoor: Vec3::ONE,
        }
    }
}

pub(crate) fn shape_of(dm: &DataModel, id: InstanceId) -> Shape {
    if dm.is_a(id, sentez_types::names::WedgePart) {
        return Shape::Wedge;
    }
    // Resolved by enum item *name* so it follows the API dump, not hard-coded numbers.
    let name = dm
        .property(id, sentez_types::names::Shape)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| {
            dm.db()
                .enum_info("PartType")
                .and_then(|e| e.by_value(v))
                .map(|i| i.name.clone())
        });
    match name.as_deref() {
        Some("Ball") => Shape::Ball,
        Some("Cylinder") => Shape::Cylinder,
        _ => Shape::Block,
    }
}

impl Scene {
    /// Everything the CPU backend can see: real boxes plus skinned-mesh proxies.
    pub fn cpu_parts(&self) -> impl Iterator<Item = &DrawPart> {
        self.parts.iter().chain(&self.proxies)
    }
}

pub(crate) fn cast_shadow(dm: &DataModel, id: InstanceId) -> bool {
    dm.property(id, sentez_types::names::CastShadow)
        .and_then(|v| v.as_bool())
        .unwrap_or(true)
}

fn draw_part(dm: &DataModel, id: InstanceId) -> Option<DrawPart> {
    let number = |name| {
        dm.property(id, name)
            .and_then(|v| v.as_f64())
            .unwrap_or_default() as f32
    };
    // The camera fades parts locally, on top of their own transparency.
    let transparency = 1.0
        - (1.0 - number(sentez_types::names::Transparency))
            * (1.0 - number(sentez_types::names::LocalTransparencyModifier).clamp(0.0, 1.0));
    if transparency >= 1.0 {
        return None;
    }
    let cf = dm
        .property(id, sentez_types::names::CFrame)
        .and_then(|v| v.as_cframe())?;
    let size = dm
        .property(id, sentez_types::names::Size)
        .and_then(|v| v.as_vector3())?;
    let color = dm
        .property(id, sentez_types::names::Color)
        .and_then(|v| v.as_color3())?;
    let material = dm
        .property(id, sentez_types::names::Material)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| {
            dm.db()
                .enum_info(sentez_types::names::Material)
                .and_then(|e| e.by_value(v))
                .map(|i| i.name.clone())
        })
        .unwrap_or_else(|| "Plastic".to_string());
    let reflectance = dm
        .property(id, sentez_types::names::Reflectance)
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0) as f32;
    Some(DrawPart {
        id,
        cframe: cf,
        size,
        color,
        transparency,
        shape: shape_of(dm, id),
        material,
        reflectance,
        cast_shadow: cast_shadow(dm, id),
        pickable: true,
    })
}

pub fn extract(dm: &DataModel) -> Scene {
    extract_with(dm, None)
}

/// [`extract`] for a project whose meshes live in `assets`.
pub fn extract_with(dm: &DataModel, assets: Option<&Path>) -> Scene {
    let mut parts = Vec::new();
    let mut proxies = Vec::new();
    let mut skinned = Vec::new();
    let mut surfaces = Vec::new();
    if let Some(ws) = dm.find_service(sentez_types::names::Workspace) {
        for id in dm.descendants(ws) {
            if dm.class(id) == Some(sentez_types::names::ForceField) {
                parts.extend(force_field::shell(dm, id));
                continue;
            }
            if constraint::supported(dm, id) {
                if constraint::visible(dm, id) {
                    constraint::append(dm, id, &mut parts);
                }
                continue;
            }
            surfaces.extend(crate::decal::extract(dm, id, assets));
            if !dm.is_a(id, sentez_types::names::BasePart)
                || dm.is_a(id, sentez_types::names::Terrain)
            {
                continue;
            }
            if let Some(model) = crate::mesh_part::asset_for(dm, id, assets) {
                if let Some(draw) = crate::mesh_part::draw_model(dm, id, model) {
                    if let Some(mut proxy) = draw_part(dm, id) {
                        proxy.transparency = 1.0 - draw.opacity;
                        proxies.push(proxy);
                    }
                    skinned.push(draw);
                }
                continue;
            }
            parts.extend(draw_part(dm, id));
        }
    }
    finish(dm, parts, proxies, skinned, surfaces)
}

enum Slot {
    Shield,
    Constraint,
    Skip,
    Part(DrawPart),
    Skinned,
    /// Depends on its host Part, so it is rebuilt on every call.
    Surface,
}

/// [`extract`] that remembers each Part's draw record between calls and recomputes only the
/// instances the DataModel journal names. Skinned meshes depend on other instances, so they are
/// drawn again on every call. Output is identical to [`extract`].
#[derive(Default)]
pub struct Extractor {
    has_links: bool,
    revision: Option<u64>,
    order: Vec<InstanceId>,
    slots: std::collections::HashMap<InstanceId, Slot>,
    recomputed: Vec<InstanceId>,
    all: bool,
    assets: Option<PathBuf>,
    stream: Option<crate::mesh_stream::Stream>,
    positions: std::collections::HashMap<InstanceId, usize>,
}

impl Extractor {
    /// A link can emit several segments with the same owner and distinct transforms.
    pub fn is_link(&self, id: InstanceId) -> bool {
        self.has_links && matches!(self.slots.get(&id), Some(Slot::Constraint | Slot::Shield))
    }

    /// Instances whose record was recomputed by the last [`Self::extract`] (skinned meshes always
    /// are); `None` when every record was.
    pub fn recomputed(&self) -> Option<&[InstanceId]> {
        (!self.all).then_some(self.recomputed.as_slice())
    }

    /// Where project meshes live; changing it rebuilds every record.
    pub fn set_assets(&mut self, assets: Option<PathBuf>) {
        if self.assets != assets {
            self.assets = assets;
            self.stream = None;
            self.revision = None;
        }
    }

    pub fn poll_models(&mut self) -> (bool, Option<std::time::Duration>) {
        let Some(root) = self.assets.as_deref() else {
            return (false, None);
        };
        let status = self.stream.get_or_insert_with(Default::default).poll(root);
        if status.0 {
            self.revision = None;
        }
        status
    }
    /// Update an existing scene in place when only independent visible parts changed.
    pub fn refresh(&mut self, dm: &DataModel, scene: &mut Scene) {
        if self.has_links || !scene.surfaces.is_empty() || !self.patch_parts(dm, scene) {
            *scene = self.extract(dm);
            self.positions
                .extend(scene.parts.iter().enumerate().map(|(i, p)| (p.id, i)));
        }
    }
    fn patch_parts(&mut self, dm: &DataModel, scene: &mut Scene) -> bool {
        let Some(ids) = self.revision.and_then(|r| dm.property_changes_since(r)) else {
            return false;
        };
        if ids.is_empty() {
            return false;
        }
        let mut updates = Vec::with_capacity(ids.len());
        for &id in &ids {
            let Some(&i) = self.positions.get(&id) else {
                return false;
            };
            if !matches!(self.slots.get(&id), Some(Slot::Part(_)))
                || scene.parts.get(i).is_none_or(|p| p.id != id)
            {
                return false;
            }
            let Some(p) = draw_part(dm, id) else {
                return false;
            };
            updates.push((i, p));
        }
        for (i, p) in updates {
            self.slots.insert(p.id, Slot::Part(p.clone()));
            scene.parts[i] = p;
        }
        self.recomputed = ids;
        self.all = false;
        self.revision = Some(dm.revision());
        true
    }
    pub fn extract(&mut self, dm: &DataModel) -> Scene {
        self.positions.clear();
        let assets = self.assets.as_deref();
        let known = self.revision.and_then(|r| dm.changes_since(r));
        self.recomputed.clear();
        match &known {
            Some(changes) => {
                for id in changes.properties.iter().chain(&changes.structure) {
                    self.slots.remove(id);
                    self.recomputed.push(*id);
                }
            }
            None => self.slots.clear(),
        }
        self.all = known.is_none();
        if known.as_ref().is_none_or(|c| !c.structure.is_empty()) {
            self.order = dm
                .find_service(sentez_types::names::Workspace)
                .map(|ws| dm.descendants(ws))
                .unwrap_or_default();
        }
        let mut parts = Vec::with_capacity(self.order.len());
        let mut skinned_ids = Vec::new();
        self.has_links = false;
        let mut surfaces = Vec::new();
        for &id in &self.order {
            let slot = self.slots.entry(id).or_insert_with(|| {
                if dm.class(id) == Some(sentez_types::names::ForceField) {
                    Slot::Shield
                } else if constraint::supported(dm, id) {
                    Slot::Constraint
                } else if dm.is_a(id, sentez_types::names::Decal) {
                    Slot::Surface
                } else if !dm.is_a(id, sentez_types::names::BasePart)
                    || dm.is_a(id, sentez_types::names::Terrain)
                {
                    Slot::Skip
                } else if dm.is_a(id, sentez_types::names::MeshPart) {
                    Slot::Skinned
                } else {
                    draw_part(dm, id).map_or(Slot::Skip, Slot::Part)
                }
            });
            match slot {
                Slot::Part(part) => parts.push(part.clone()),
                Slot::Shield => {
                    if let Some(shield) = force_field::shell(dm, id) {
                        self.has_links = true;
                        parts.push(shield);
                    }
                }
                Slot::Constraint => {
                    // Coincident endpoints can separate on the next part-only update.
                    if constraint::visible(dm, id) {
                        self.has_links = true;
                        constraint::append(dm, id, &mut parts);
                    }
                }
                Slot::Skinned => skinned_ids.push(id),
                Slot::Surface => surfaces.extend(crate::decal::extract(dm, id, assets)),
                Slot::Skip => {}
            }
        }
        let (mut proxies, mut skinned) = (Vec::new(), Vec::new());
        let mut used = std::collections::HashSet::new();
        for &id in &skinned_ids {
            self.recomputed.push(id);
            let content = dm.property(id, sentez_types::names::MeshId);
            let model = match (&mut self.stream, content.as_ref().and_then(|v| v.as_str())) {
                (Some(stream), Some(name))
                    if name.starts_with(sentez_types::asset_id::project_prefix()) =>
                {
                    used.insert(name.to_owned());
                    stream
                        .lookup(name)
                        .map(crate::mesh_part::MeshSource::project)
                }
                _ => crate::mesh_part::asset_for(dm, id, assets),
            };
            let Some(model) = model else {
                if let Some(part) = draw_part(dm, id) {
                    parts.push(part);
                }
                continue;
            };
            if let Some(draw) = crate::mesh_part::draw_model(dm, id, model) {
                if let Some(mut proxy) = draw_part(dm, id) {
                    proxy.transparency = 1.0 - draw.opacity;
                    proxies.push(proxy);
                }
                skinned.push(draw);
            }
        }
        if let Some(stream) = &mut self.stream {
            stream.retain(&used);
        }
        if self.slots.len() > self.order.len().saturating_mul(2) {
            let alive: std::collections::HashSet<_> = self.order.iter().copied().collect();
            self.slots.retain(|id, _| alive.contains(id));
        }
        self.revision = Some(dm.revision());
        finish(dm, parts, proxies, skinned, surfaces)
    }
}

fn finish(
    dm: &DataModel,
    parts: Vec<DrawPart>,
    proxies: Vec<DrawPart>,
    skinned: Vec<crate::skinned::SkinnedDraw>,
    mut surfaces: Vec<crate::decal::Surface>,
) -> Scene {
    surfaces.sort_by_key(|s| s.zindex);
    let crate::lighting::Sun {
        environment,
        to_sun,
        daylight,
        global_shadows,
    } = crate::lighting::read(dm);
    let (sky, sky_settings) = crate::sky::read(dm);
    Scene {
        environment,
        global_shadows,
        parts,
        proxies,
        skinned,
        surfaces,
        sky,
        sky_settings,
        light_dir: -to_sun,
        daylight,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::Variant;

    #[test]
    fn lighting_changes_refresh_both_backends() {
        use sentez_types::names as n;
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let lighting = dm.get_service(n::Lighting).unwrap();
        let mut cache = Extractor::default();
        let mut scene = cache.extract(&dm);
        assert_eq!(scene.environment.specular, 1.);
        for (key, value) in [
            (n::EnvironmentSpecularScale, 0.),
            (n::EnvironmentDiffuseScale, 0.5),
            (n::ExposureCompensation, -1.),
        ] {
            dm.set_property(lighting, key, Variant::Float(value)).unwrap();
        }
        cache.refresh(&dm, &mut scene);
        assert_eq!(scene.environment.specular, 0.);
        assert_eq!(scene.environment.diffuse, 0.5);
        assert_eq!(scene.environment.exposure(), 0.5);
    }

    #[test]
    fn shield_follows_parent_and_hides_without_removing_protection() {
        use sentez_types::names as n;
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service(n::Workspace).unwrap();
        let part = dm.create(n::Part).unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        let shield = dm.create(n::ForceField).unwrap();
        dm.set_parent(shield, Some(part)).unwrap();
        let mut cache = Extractor::default();
        let mut scene = cache.extract(&dm);
        let at = Vector3::new(7., 1., 2.);
        dm.set_property(part, n::CFrame, Variant::CFrame(CFrame::from_position(at)))
            .unwrap();
        cache.refresh(&dm, &mut scene);
        let bubble = scene.parts.iter().find(|p| p.id == shield).unwrap();
        assert_eq!(bubble.cframe.position, at);
        assert!(!bubble.pickable && !bubble.cast_shadow);
        assert!(bubble.transparency > 0. && bubble.transparency < 1.);
        dm.set_property(shield, n::Visible, Variant::Bool(false))
            .unwrap();
        cache.refresh(&dm, &mut scene);
        assert!(scene.parts.iter().all(|p| p.id != shield));
        assert!(dm.exists(shield));
    }

    fn same(extractor: &mut Extractor, dm: &DataModel) -> bool {
        let fresh = extract(dm);
        let cached = extractor.extract(dm);
        assert_eq!(format!("{:?}", fresh.parts), format!("{:?}", cached.parts));
        assert_eq!(fresh.proxies.len(), cached.proxies.len());
        assert_eq!(fresh.surfaces, cached.surfaces);
        extractor.recomputed().is_some()
    }

    #[test]
    fn bulk_add_edit_and_detach_preserve_draw_order() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service("Workspace").unwrap();
        let mut cache = Extractor::default();
        same(&mut cache, &dm);
        let mut ids = Vec::new();
        for _ in 0..512 {
            let part = dm.create("Part").unwrap();
            dm.set_parent(part, Some(ws)).unwrap();
            ids.push(part);
        }
        same(&mut cache, &dm);
        let order = cache.order.as_ptr();
        dm.set_property(ids[0], "Transparency", Variant::Float(0.5))
            .unwrap();
        assert!(same(&mut cache, &dm));
        assert_eq!(cache.order.as_ptr(), order);
        for id in ids.into_iter().rev() {
            dm.set_parent(id, None).unwrap();
        }
        same(&mut cache, &dm);
    }

    #[test]
    fn a_part_the_camera_hides_is_not_drawn() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
        let part = dm.create("Part").unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        let mut extractor = Extractor::default();
        for (own, local, drawn) in [
            (0.0, 0.0, Some(0.0)),
            (0.5, 0.5, Some(0.75)),
            (0.0, 1.0, None),
        ] {
            for (name, value) in [
                (sentez_types::names::Transparency, own),
                (sentez_types::names::LocalTransparencyModifier, local),
            ] {
                dm.set_property(part, name, Variant::Float(value)).unwrap();
            }
            same(&mut extractor, &dm);
            let seen = extract(&dm).parts.first().map(|p| p.transparency);
            assert_eq!(seen, drawn, "{own} {local}");
        }
    }

    #[test]
    fn the_cached_extract_matches_a_full_extract_through_random_edits() {
        for seed in 0..20u64 {
            let mut dm = DataModel::new(sentez_reflection::embedded());
            let ws = dm.find_service(sentez_types::names::Workspace).unwrap();
            let folder = dm.create("Folder").unwrap();
            dm.set_parent(folder, Some(ws)).unwrap();
            let mut extractor = Extractor::default();
            let mut incremental = 0;
            let mut ids: Vec<InstanceId> = Vec::new();
            let mut state = seed + 1;
            let mut next = |n: usize| {
                state = state
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (state >> 33) as usize % n
            };
            for step in 0..120 {
                match next(6) {
                    0 | 1 => {
                        let part = dm.create("Part").unwrap();
                        dm.set_parent(part, Some(ws)).unwrap();
                        ids.push(part);
                    }
                    2 if !ids.is_empty() => {
                        let id = ids[next(ids.len())];
                        let v = Vector3::new(next(50) as f32, 1.0, 2.0);
                        dm.set_property(id, "Position", Variant::Vector3(v)).ok();
                    }
                    3 if !ids.is_empty() => {
                        let id = ids[next(ids.len())];
                        let t = if next(2) == 0 { 1.0 } else { 0.0 };
                        dm.set_property(id, "Transparency", Variant::Float(t)).ok();
                    }
                    4 if !ids.is_empty() => {
                        let id = ids[next(ids.len())];
                        let to = [Some(folder), Some(ws), None][next(3)];
                        dm.set_parent(id, to).ok();
                    }
                    5 if !ids.is_empty() => {
                        let id = ids.swap_remove(next(ids.len()));
                        dm.destroy(id);
                    }
                    _ => {}
                }
                if step % 3 == 0 {
                    incremental += usize::from(same(&mut extractor, &dm));
                }
            }
            assert!(incremental > 20);
            same(&mut extractor, &dm);
        }
    }
}

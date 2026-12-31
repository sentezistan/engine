//! Visual-only shell. Damage protection remains the Humanoid's responsibility.
use super::*;
use sentez_types::names as n;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Shield {
    padding: f32,
    character_radius: f32,
    part_radius: f32,
    model_radius: f32,
    transparency: f32,
    color: (u8, u8, u8),
    anchors: Vec<String>,
}
static STYLE: LazyLock<Shield> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/engine/force_field.toml"
    ))
    .expect("shield style")
});

fn bounds(dm: &DataModel, parent: InstanceId) -> Option<(Vec3, f32)> {
    let frame = |id| dm.property(id, n::CFrame)?.as_cframe();
    let size = |id| Some(dm.property(id, n::Size)?.as_vector3()?.to_glam().abs());
    if dm.is_a(parent, n::BasePart) {
        let radius = (size(parent)?.length() / 2. + STYLE.padding).max(STYLE.part_radius);
        return Some((frame(parent)?.position.to_glam(), radius));
    }
    if !dm.is_a(parent, n::Model) || dm.class(parent) == Some(n::Workspace) {
        return None;
    }
    if let Some(anchor) = STYLE
        .anchors
        .iter()
        .find_map(|name| frame(dm.find_first_child(parent, name, false)?))
    {
        return Some((anchor.position.to_glam(), STYLE.character_radius));
    }
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = -min;
    for part in dm.descendants(parent) {
        if !dm.is_a(part, n::BasePart) {
            continue;
        }
        let (Some(cf), Some(size)) = (frame(part), size(part)) else {
            continue;
        };
        let half = cf.rotation.abs() * size / 2.;
        let center = cf.position.to_glam();
        min = min.min(center - half);
        max = max.max(center + half);
    }
    if !min.is_finite() || !max.is_finite() {
        return None;
    }
    Some((
        min.midpoint(max),
        ((max - min).length() / 2. + STYLE.padding).max(STYLE.model_radius),
    ))
}

pub(super) fn shell(dm: &DataModel, id: InstanceId) -> Option<DrawPart> {
    if !dm.property(id, n::Visible)?.as_bool()? {
        return None;
    }
    let (center, radius) = bounds(dm, dm.parent(id)?)?;
    let (r, g, b) = STYLE.color;
    Some(DrawPart {
        id,
        shape: Shape::Ball,
        material: n::ForceField.into(),
        cframe: CFrame::from_position(Vector3::from_glam(center)),
        size: Vector3::from_glam(Vec3::splat(radius * 2.)),
        color: Color3::from_rgb(r, g, b),
        reflectance: 0.,
        transparency: STYLE.transparency,
        cast_shadow: false,
        pickable: false,
    })
}

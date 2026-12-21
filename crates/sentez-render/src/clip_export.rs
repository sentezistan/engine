//! Bakes the imported character animations into native `sentez-anim` clips: uniformly sampled,
//! bone deltas relative to the bind pose, translation in studs.
use crate::character::{build, height_scale, load, CHARACTER_BYTES};
use crate::skinned::SkinnedAsset;
use sentez_anim::{BoneCurve, Clip, SETTINGS};
use sentez_dom::character::{Rig, RIG};
use sentez_import::{Channel, ChannelProperty, ImportedModel};
use sentez_types::glam::{Quat, Vec3};

const QUAT_STRIDE: usize = std::mem::size_of::<Quat>() / std::mem::size_of::<f32>();
const VEC3_STRIDE: usize = std::mem::size_of::<Vec3>() / std::mem::size_of::<f32>();

fn round(v: f32) -> f32 {
    let k = SETTINGS.export.quantum;
    (v * k).round() / k + 0.0
}

fn channel(clip: &sentez_import::Clip, node: usize, property: ChannelProperty) -> Option<&Channel> {
    clip.channels
        .iter()
        .find(|c| c.node == node && c.property == property)
}

fn bake_clip(
    model: &ImportedModel,
    asset: &SkinnedAsset,
    scale: f32,
    source: &sentez_import::Clip,
) -> Clip {
    let cfg = &SETTINGS.export;
    let length = source.duration.max(cfg.sample_hz.recip());
    let frames = ((length * cfg.sample_hz).round() as usize + 1).max(cfg.min_frames);
    let span = (frames - 1) as f32;
    let mut bones = Vec::new();
    for bone in &RIG.bone {
        let Some(node) = model.find_node(&bone.name) else {
            continue;
        };
        let rest = asset.rest_locals()[node];
        let inv = rest.rotation.inverse();
        let rot_ch = channel(source, node, ChannelProperty::Rotation);
        let pos_ch = channel(source, node, ChannelProperty::Translation);
        let mut rotation = Vec::new();
        let mut position = Vec::new();
        let mut rot_moves = false;
        let mut pos_moves = false;
        let mut prev = Quat::IDENTITY;
        for f in 0..frames {
            let time = f as f32 / span * length;
            let q = rot_ch
                .and_then(|c| c.sample(time))
                .map_or(rest.rotation, |v| Quat::from_vec4(v).normalize());
            let mut d = (inv * q).normalize();
            if d.dot(prev) < 0.0 {
                d = -d;
            }
            prev = d;
            rot_moves |= d.angle_between(Quat::IDENTITY) > cfg.epsilon;
            rotation.extend(d.to_array().map(round));
            let t = pos_ch
                .and_then(|c| c.sample(time))
                .map_or(rest.translation, |v| v.truncate());
            let p = inv * (t - rest.translation) * scale;
            pos_moves |= p.length() > cfg.epsilon;
            position.extend(p.to_array().map(round));
        }
        if !rot_moves {
            rotation.clear();
        }
        if !pos_moves {
            position.clear();
        }
        if rot_moves || pos_moves {
            bones.push(BoneCurve {
                name: bone.name.clone(),
                rotation,
                position,
            });
        }
    }
    Clip {
        name: source.name.clone(),
        length,
        looped: source.name.ends_with(&cfg.loop_suffix),
        frames,
        keyframes: Vec::new(),
        markers: Vec::new(),
        bones,
    }
}

/// Every animation of the default character asset, baked.
pub fn export_all() -> Result<Vec<Clip>, String> {
    export_with(&RIG, CHARACTER_BYTES)
}

fn export_with(rig: &Rig, bytes: &[u8]) -> Result<Vec<Clip>, String> {
    let (model, asset) = build(rig, bytes)?;
    let scale = height_scale(&asset);
    Ok(model
        .clips
        .iter()
        .map(|c| bake_clip(&model, &asset, scale, c))
        .collect())
}

/// Bone locals (translation in model units, rotation) a baked frame resolves to; for drift checks.
pub fn rest_relative_local(
    clip: &Clip,
    bone: &str,
    frame: usize,
) -> Result<Option<(Vec3, Quat)>, String> {
    let (_, asset) = load()?;
    let scale = height_scale(&asset);
    let Some(node) = asset.node_index(bone) else {
        return Ok(None);
    };
    let rest = asset.rest_locals()[node];
    let curve = clip.bones.iter().find(|b| b.name == bone);
    let rot = curve
        .filter(|c| !c.rotation.is_empty())
        .map_or(Quat::IDENTITY, |c| {
            Quat::from_slice(&c.rotation[frame * QUAT_STRIDE..(frame + 1) * QUAT_STRIDE])
        });
    let pos = curve
        .filter(|c| !c.position.is_empty())
        .map_or(Vec3::ZERO, |c| {
            Vec3::from_slice(&c.position[frame * VEC3_STRIDE..(frame + 1) * VEC3_STRIDE])
        });
    Ok(Some((
        rest.translation + rest.rotation * pos / scale,
        rest.rotation * rot,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corrupt_embedded_asset_is_an_error_not_a_panic() {
        let mut corrupt = CHARACTER_BYTES.to_vec();
        corrupt.truncate(corrupt.len() / 2);
        assert!(export_with(&RIG, &corrupt).is_err());
        assert!(export_with(&RIG, &[]).is_err());
    }

    #[test]
    fn the_shipped_asset_exports_every_clip() {
        assert!(!export_all().unwrap().is_empty());
    }
}

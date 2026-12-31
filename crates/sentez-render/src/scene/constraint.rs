use super::{CFrame, Color3, DataModel, DrawPart, InstanceId, Shape, Vec3, Vector3};
use sentez_types::glam::{Mat3, Quat};
use sentez_types::{names as n, Variant};
use std::sync::LazyLock;

mod rope;

#[derive(serde::Deserialize)]
struct Geometry {
    rope_segments: u32,
    minimum_span_ratio: f64,
    spring_segments_per_turn: u32,
    maximum_turns: f32,
}

static GEOMETRY: LazyLock<Geometry> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../data/config/engine/constraint_geometry.toml"
    ))
    .unwrap()
});

pub(super) fn supported(dm: &DataModel, id: InstanceId) -> bool {
    matches!(
        dm.class(id),
        Some(n::RopeConstraint | n::RodConstraint | n::SpringConstraint)
    )
}

fn endpoint(dm: &DataModel, id: InstanceId, key: &str) -> Option<CFrame> {
    let Variant::Ref(Some(at)) = dm.property(id, key)? else {
        return None;
    };
    if !dm.is_a(at, n::Attachment) || !dm.is_descendant_of(at, dm.find_service(n::Workspace)?) {
        return None;
    }
    sentez_dom::attachment::world(dm, at, true)
}

pub(super) fn visible(dm: &DataModel, id: InstanceId) -> bool {
    matches!(dm.property(id, n::Visible), Some(Variant::Bool(true)))
}

pub(super) fn append(dm: &DataModel, id: InstanceId, parts: &mut Vec<DrawPart>) {
    let (Some(start), Some(end)) = (
        endpoint(dm, id, n::Attachment0),
        endpoint(dm, id, n::Attachment1),
    ) else {
        return;
    };
    let number = |key| {
        dm.property(id, key)
            .and_then(|v| v.as_f64())
            .map(|x| x as f32)
            .filter(|x| x.is_finite())
            .unwrap_or_default()
    };
    let width = number(n::Thickness);
    let a = start.position.to_glam();
    let b = end.position.to_glam();
    let delta = b - a;
    if width <= 0.0 || !delta.is_finite() {
        return;
    }
    let code = number(n::Color) as i64;
    let color = sentez_dom::brick_palette()
        .iter()
        .find(|c| c.number == code)
        .map(|c| Color3::from_rgb(c.rgb.0, c.rgb.1, c.rgb.2))
        .or_else(|| dm.property(id, n::Color)?.as_color3())
        .unwrap_or_default();
    let mut last = a;
    let mut line_to = |point: Vec3| {
        let edge = point - last;
        let Some(direction) = edge.try_normalize() else {
            return;
        };
        parts.push(DrawPart {
            id,
            cframe: CFrame {
                position: Vector3::from_glam(last + edge / 2.0),
                rotation: Mat3::from_quat(Quat::from_rotation_arc(Vec3::X, direction)),
            },
            size: Vector3::new(edge.length(), width, width),
            color,
            transparency: 0.0,
            shape: Shape::Cylinder,
            material: String::new(),
            reflectance: 0.0,
            cast_shadow: true,
            pickable: true,
        });
        last = point;
    };
    match dm.class(id) {
        Some(n::RopeConstraint) => {
            let length = if matches!(dm.property(id, n::WinchEnabled), Some(Variant::Bool(true))) {
                number(n::WinchTarget).max(delta.length())
            } else {
                number(n::Length)
            };
            rope::interior(a, b, length, &mut line_to);
        }
        Some(n::SpringConstraint) => {
            let Some(axis) = delta.try_normalize() else {
                return;
            };
            let turns = number(n::Coils).clamp(0.0, GEOMETRY.maximum_turns);
            let radius = number(n::Radius).max(0.0);
            if turns > 0.0 && radius > 0.0 {
                let side = [
                    start.rotation.y_axis,
                    start.rotation.z_axis,
                    start.rotation.x_axis,
                ]
                .into_iter()
                .find_map(|up| axis.cross(up).try_normalize())
                .unwrap_or_else(|| axis.any_orthonormal_vector());
                let radial = side.cross(axis);
                let steps =
                    (turns.max(1.0) * GEOMETRY.spring_segments_per_turn as f32).ceil() as usize;
                for i in 1..steps {
                    let t = i as f32 / steps as f32;
                    let (s, c) = (t * turns * std::f32::consts::TAU).sin_cos();
                    line_to(a + delta * t + radius * (radial * c + side * s));
                }
            }
        }
        _ => {}
    }
    line_to(b);
}

#[cfg(test)]
mod tests;

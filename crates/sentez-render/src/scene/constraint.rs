use super::{CFrame, Color3, DataModel, DrawPart, InstanceId, Shape, Vec3, Vector3};
use sentez_types::glam::{Mat3, Quat};
use sentez_types::{names as n, Variant};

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
    let Some(axis) = delta.try_normalize() else {
        return;
    };
    if width <= 0.0 {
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
                position: Vector3::from_glam(last + edge * 0.5),
                rotation: Mat3::from_quat(Quat::from_rotation_arc(Vec3::X, direction)),
            },
            size: Vector3::new(edge.length(), width, width),
            color,
            transparency: 0.0,
            shape: Shape::Cylinder,
            material: String::new(),
            reflectance: 0.0,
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
            if length > delta.length() {
                let depth = sag(delta, length);
                for i in 1..ROPE_STEPS {
                    line_to(a + rope_point(delta, depth, i));
                }
            }
        }
        Some(n::SpringConstraint) => {
            let turns = number(n::Coils).clamp(0.0, 16.0);
            let radius = number(n::Radius).max(0.0);
            if turns > 0.0 && radius > 0.0 {
                let up = start.rotation.y_axis;
                let side = axis
                    .cross(up)
                    .try_normalize()
                    .unwrap_or_else(|| axis.any_orthonormal_vector());
                let radial = side.cross(axis);
                let steps = (turns * 12.0).ceil().max(4.0) as usize;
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

const ROPE_STEPS: usize = 20;

fn rope_point(delta: Vec3, depth: f32, i: usize) -> Vec3 {
    let t = i as f32 / ROPE_STEPS as f32;
    delta * t - Vec3::Y * (4.0 * depth * t * (1.0 - t))
}

// Fit the length of the actual polyline, including unequal attachment heights.
fn sag(delta: Vec3, length: f32) -> f32 {
    let (mut low, mut high) = (0.0, length);
    for _ in 0..12 {
        let depth = (low + high) * 0.5;
        let mut previous = Vec3::ZERO;
        let mut distance = 0.0;
        for i in 1..=ROPE_STEPS {
            let point = rope_point(delta, depth, i);
            distance += point.distance(previous);
            previous = point;
        }
        if distance < length {
            low = depth;
        } else {
            high = depth;
        }
    }
    (low + high) * 0.5
}

#[cfg(test)]
mod tests;

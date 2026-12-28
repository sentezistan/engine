//! Studio distances are metric. Files and scripts retain their original coordinates.
#[cfg(test)]
use sentez_types::names as n;
use sentez_types::Variant;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Units {
    model_units: Vec<ModelUnit>,
    meters_per_unit: f32,
    distance_vectors: std::collections::HashSet<String>,
}

#[derive(serde::Deserialize)]
pub struct ModelUnit {
    pub label: String,
    pub meters: f32,
}
pub fn model_units() -> &'static [ModelUnit] {
    &units().model_units
}
fn units() -> &'static Units {
    static SCALE: LazyLock<Units> = LazyLock::new(|| {
        let units: Units = toml::from_str(include_str!("../../../data/config/engine/units.toml"))
            .expect(stringify!(Units));
        assert!(units.meters_per_unit.is_finite() && units.meters_per_unit > 0.);
        units
    });
    &SCALE
}
pub fn world_to_meters() -> f32 {
    units().meters_per_unit
}
pub fn meters(value: f32) -> f32 {
    value * world_to_meters()
}
pub fn world(value: f32) -> f32 {
    value / world_to_meters()
}

pub fn component_scale(name: &str, value: &Variant, index: usize) -> f64 {
    let distance = match value {
        Variant::Vector3(_) => units().distance_vectors.contains(name),
        Variant::CFrame(_) => index <= 2,
        _ => false,
    };
    if distance {
        f64::from(world_to_meters())
    } else {
        1.
    }
}

pub fn scaled(name: &str, mut value: Variant, scale: f32) -> Variant {
    match &mut value {
        Variant::Vector3(v) if units().distance_vectors.contains(name) => *v = *v * scale,
        Variant::CFrame(cf) => cf.position = cf.position * scale,
        _ => {}
    }
    value
}

#[test]
fn distances_round_trip_without_changing_rotation_or_direction() {
    use sentez_types::{CFrame, Vector3};
    let v = Vector3::new(1., 2., -4.);
    assert_eq!(
        component_scale(n::WorldPosition, &Variant::Vector3(v), 0),
        f64::from(world_to_meters())
    );
    let cf = Variant::CFrame(CFrame::from_position(v));
    let display = scaled(n::CFrame, cf.clone(), world_to_meters());
    assert_eq!(component_scale(n::CFrame, &cf, 3), 1.);
    assert_eq!(scaled(n::CFrame, display, world(1.)), cf);
    assert_eq!(meters(10.), 2.8);
    assert_eq!(model_units()[0].meters, 1.);
    assert!(model_units()
        .iter()
        .all(|u| u.meters.is_finite() && u.meters > 0.));
    assert_eq!(
        scaled(n::Orientation, Variant::Vector3(v), world_to_meters()),
        Variant::Vector3(v)
    );
}

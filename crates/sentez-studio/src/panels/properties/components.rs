//! Splits compound values (Vector3, UDim2, Color3 …) into editable numbers and back.

use sentez_types::{
    CFrame, Color3, NumberRange, Ray, Rect, UDim, UDim2, Variant, Vector2, Vector3,
};

pub fn labels(v: &Variant) -> Option<Vec<&'static str>> {
    Some(match v {
        Variant::Vector2(_) => vec![sentez_types::names::X, sentez_types::names::Y],
        Variant::Vector3(_) => vec![sentez_types::names::X, sentez_types::names::Y, "Z"],
        Variant::Color3(_) => vec!["R", "G", sentez_types::names::B],
        Variant::NumberRange(_) => vec![sentez_types::text::get("studio_components.min"), "Max"],
        Variant::Rect(_) => vec![
            sentez_types::text::get("studio_components.min_x"),
            sentez_types::text::get("studio_components.min_y"),
            sentez_types::text::get("studio_components.max_x"),
            sentez_types::text::get("studio_components.max_y"),
        ],
        Variant::Ray(_) => vec![
            sentez_types::text::get("studio_components.origin_x"),
            sentez_types::text::get("studio_components.origin_y"),
            sentez_types::text::get("studio_components.origin_z"),
            sentez_types::text::get("studio_components.direction_x"),
            sentez_types::text::get("studio_components.direction_y"),
            sentez_types::text::get("studio_components.direction_z"),
        ],
        Variant::UDim(_) => vec![sentez_types::names::Scale, sentez_types::names::Offset],
        Variant::UDim2(_) => vec!["X Scale", "X Offset", "Y Scale", "Y Offset"],
        Variant::CFrame(_) => vec![
            sentez_types::text::get("studio_components.position_x"),
            sentez_types::text::get("studio_components.position_y"),
            sentez_types::text::get("studio_components.position_z"),
            sentez_types::text::get("studio_components.rotation_x"),
            sentez_types::text::get("studio_components.rotation_y"),
            sentez_types::text::get("studio_components.rotation_z"),
        ],
        _ => return None,
    })
}

/// Colour channels are shown as 0-255.
pub fn get(v: &Variant) -> Option<Vec<f64>> {
    Some(match v {
        Variant::Vector2(v) => vec![v.x as f64, v.y as f64],
        Variant::Vector3(v) => vec![v.x as f64, v.y as f64, v.z as f64],
        Variant::Color3(c) => [c.r, c.g, c.b]
            .iter()
            .map(|x| (x * f32::from(u8::MAX)).round() as f64)
            .collect(),
        Variant::NumberRange(r) => vec![r.min as f64, r.max as f64],
        Variant::Rect(r) => vec![
            r.min.x as f64,
            r.min.y as f64,
            r.max.x as f64,
            r.max.y as f64,
        ],
        Variant::Ray(r) => vec![
            r.origin.x as f64,
            r.origin.y as f64,
            r.origin.z as f64,
            r.direction.x as f64,
            r.direction.y as f64,
            r.direction.z as f64,
        ],
        Variant::UDim(u) => vec![u.scale as f64, u.offset as f64],
        Variant::UDim2(u) => vec![
            u.x.scale as f64,
            u.x.offset as f64,
            u.y.scale as f64,
            u.y.offset as f64,
        ],
        Variant::CFrame(c) => {
            let (rx, ry, rz) = c.to_euler_angles_xyz();
            vec![
                c.position.x as f64,
                c.position.y as f64,
                c.position.z as f64,
                rx.to_degrees() as f64,
                ry.to_degrees() as f64,
                rz.to_degrees() as f64,
            ]
        }
        _ => return None,
    })
}

/// Rebuilds a value of the same type as `template` from all of its components.
pub fn from_all(template: &Variant, n: &[f64]) -> Option<Variant> {
    if n.iter().any(|&x| !(x as f32).is_finite()) {
        return None;
    }
    let f = |i: usize| n.get(i).copied().map(|x| x as f32);
    let o = |i: usize| n.get(i).copied().map(|x| x.round() as i32);
    Some(match template {
        Variant::Vector2(_) => Variant::Vector2(Vector2::new(f(0)?, f(1)?)),
        Variant::Vector3(_) => Variant::Vector3(Vector3::new(f(0)?, f(1)?, f(2)?)),
        Variant::Color3(_) => {
            let c = |i: usize| f(i).map(|x| (x / f32::from(u8::MAX)).clamp(0.0, 1.0));
            Variant::Color3(Color3::new(c(0)?, c(1)?, c(2)?))
        }
        Variant::NumberRange(_) => Variant::NumberRange(NumberRange::new(f(0)?, f(1)?)),
        Variant::Rect(_) => Variant::Rect(Rect::new(
            Vector2::new(f(0)?, f(1)?),
            Vector2::new(f(2)?, f(3)?),
        )),
        Variant::Ray(_) => Variant::Ray(Ray::new(
            Vector3::new(f(0)?, f(1)?, f(2)?),
            Vector3::new(f(3)?, f(4)?, f(5)?),
        )),
        Variant::UDim(_) => Variant::UDim(UDim::new(f(0)?, o(1)?)),
        Variant::UDim2(_) => Variant::UDim2(UDim2::new(f(0)?, o(1)?, f(2)?, o(3)?)),
        Variant::CFrame(_) => {
            let rot = CFrame::from_euler_angles_xyz(
                f(3)?.to_radians(),
                f(4)?.to_radians(),
                f(5)?.to_radians(),
            );
            Variant::CFrame(CFrame {
                position: Vector3::new(f(0)?, f(1)?, f(2)?),
                rotation: rot.rotation,
            })
        }
        _ => return None,
    })
}

pub fn set(v: &Variant, index: usize, x: f64) -> Option<Variant> {
    if !(x as f32).is_finite() {
        return None;
    }
    match v {
        Variant::CFrame(frame) if index < 3 => {
            let mut result = *frame;
            let p = &mut result.position;
            *[&mut p.x, &mut p.y, &mut p.z][index] = x as f32;
            return Some(Variant::CFrame(result));
        }
        Variant::Color3(color) if index < 3 => {
            let mut result = *color;
            *[&mut result.r, &mut result.g, &mut result.b][index] =
                (x as f32 / f32::from(u8::MAX)).clamp(0.0, 1.0);
            return Some(Variant::Color3(result));
        }
        _ => {}
    }
    let mut n = get(v)?;
    *n.get_mut(index)? = x;
    from_all(v, &n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vector_component_edit_changes_only_that_axis() {
        let v = Variant::Vector3(Vector3::new(1.0, 2.0, 3.0));
        assert_eq!(get(&set(&v, 1, 9.0).unwrap()).unwrap(), vec![1.0, 9.0, 3.0]);
    }

    #[test]
    fn udim2_offsets_round_to_integers() {
        let v = Variant::UDim2(UDim2::new(0.5, 10, 0.0, 0));
        let w = set(&v, 1, 12.6).unwrap();
        assert_eq!(get(&w).unwrap(), vec![0.5, 13.0, 0.0, 0.0]);
    }

    #[test]
    fn colour_channels_are_0_to_255_and_clamped() {
        let v = Variant::Color3(Color3::new(1.0, 0.0, 0.0));
        assert_eq!(get(&v).unwrap(), vec![255.0, 0.0, 0.0]);
        let w = set(&v, 2, 999.0).unwrap();
        assert_eq!(get(&w).unwrap(), vec![255.0, 0.0, 255.0]);
    }

    #[test]
    fn axis_edits_preserve_unedited_precision() {
        let mut frame = CFrame::from_euler_angles_xyz(0.7, 1.2, -0.6);
        let edited = set(&Variant::CFrame(frame), 1, 3.0);
        frame.position.y = 3.0;
        assert_eq!(edited, Some(Variant::CFrame(frame)));
        let color = Variant::Color3(Color3::new(0.123, 0.456, 0.789));
        assert_eq!(
            set(&color, 1, 255.0),
            Some(Variant::Color3(Color3::new(0.123, 1.0, 0.789)))
        );
        assert!(set(&color, 0, f64::NAN).is_none());
    }

    #[test]
    fn cframe_keeps_position_when_rotated() {
        let v = Variant::CFrame(CFrame::from_position(Vector3::new(1.0, 2.0, 3.0)));
        let w = set(&v, 4, 90.0).unwrap();
        let n = get(&w).unwrap();
        assert_eq!(&n[..3], &[1.0, 2.0, 3.0]);
        assert!((n[4] - 90.0).abs() < 1e-3);
    }

    #[test]
    fn rect_ray_and_range_components_round_trip() {
        let rect = Variant::Rect(Rect::default());
        assert_eq!(
            get(&set(&rect, 2, 64.0).unwrap()).unwrap(),
            vec![0.0, 0.0, 64.0, 0.0]
        );
        let ray = Variant::Ray(Ray::default());
        assert_eq!(
            get(&set(&ray, 5, -2.0).unwrap()).unwrap(),
            vec![0.0, 0.0, 0.0, 0.0, 0.0, -2.0]
        );
        let range = Variant::NumberRange(NumberRange::new(2.0, 5.0));
        assert_eq!(
            set(&range, 0, 1.0).unwrap(),
            Variant::NumberRange(NumberRange::new(1.0, 5.0))
        );
    }

    #[test]
    fn plain_values_have_no_components() {
        assert!(labels(&Variant::Bool(true)).is_none());
        assert!(get(&Variant::String("x".into())).is_none());
    }
}

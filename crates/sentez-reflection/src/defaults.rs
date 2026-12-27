//! The zero value used when a property has no recorded default.

use crate::model::{ValueCategory, ValueType};
use sentez_types::{
    Axes, CFrame, Color3, ColorSequence, EnumValue, Faces, NumberRange, NumberSequence, Ray, Rect,
    UDim, UDim2, Variant, Vector2, Vector3,
};

/// Fallback when the defaults table is silent. Mirrors Roblox's "zero-initialised" behaviour.
pub fn zero_value(ty: &ValueType) -> Variant {
    match ty.category {
        ValueCategory::Class | ValueCategory::ExternalClass => Variant::Ref(None),
        ValueCategory::Enum => Variant::Enum(EnumValue::new(ty.name.clone(), 0)),
        _ => match ty.name.as_str() {
            "bool" => Variant::Bool(false),
            "int" | "int64" | sentez_types::names::BrickColor => Variant::Int(0),
            "float" | "double" => Variant::Float(0.0),
            "string" | sentez_types::names::Font | "ProtectedString" | "SharedString" => {
                Variant::String(String::new())
            }
            "Content" | sentez_types::names::ContentId => Variant::Content(String::new()),
            "Vector2" => Variant::Vector2(Vector2::ZERO),
            "Vector3" => Variant::Vector3(Vector3::ZERO),
            sentez_types::names::CFrame => Variant::CFrame(CFrame::IDENTITY),
            sentez_types::names::Color3 => Variant::Color3(Color3::new(0.0, 0.0, 0.0)),
            "UDim" => Variant::UDim(UDim::default()),
            "UDim2" => Variant::UDim2(UDim2::default()),
            "PhysicalProperties" => Variant::PhysicalProperties(None),
            "NumberRange" => Variant::NumberRange(NumberRange::default()),
            "NumberSequence" => Variant::NumberSequence(NumberSequence::default()),
            "ColorSequence" => Variant::ColorSequence(ColorSequence::default()),
            "Rect" => Variant::Rect(Rect::default()),
            "Ray" => Variant::Ray(Ray::default()),
            sentez_types::names::Faces => Variant::Faces(Faces::default()),
            sentez_types::names::Axes => Variant::Axes(Axes::default()),
            other => Variant::Unsupported(other.to_owned()),
        },
    }
}

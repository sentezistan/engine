//! Shape of a class or enum definition written in code (`classes/`), and the macros that write it.
//! See `docs/CLASS-SYSTEM.md`.

use crate::model::ValueCategory;
use sentez_types::Variant;

pub type DefaultFn = fn() -> Variant;

/// Who may read or write a member, as scripts and the editor see it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Security {
    None,
    PluginSecurity,
    LocalUserSecurity,
    RobloxScriptSecurity,
    RobloxSecurity,
    NotAccessibleSecurity,
}

pub struct ParamDef {
    pub name: &'static str,
    pub category: ValueCategory,
    pub ty: &'static str,
    pub default: Option<&'static str>,
}

pub struct PropertyDef {
    pub name: &'static str,
    pub category: ValueCategory,
    pub ty: &'static str,
    /// Properties panel group.
    pub group: &'static str,
    pub tags: &'static [&'static str],
    pub read: Security,
    pub write: Security,
    pub save: bool,
    pub load: bool,
    pub default: Option<DefaultFn>,
}

/// A function or a callback.
pub struct FunctionDef {
    pub name: &'static str,
    pub params: &'static [ParamDef],
    pub returns: (ValueCategory, &'static str),
    pub tags: &'static [&'static str],
    pub read: Security,
}

pub struct EventDef {
    pub name: &'static str,
    pub params: &'static [ParamDef],
    pub tags: &'static [&'static str],
    pub read: Security,
}

pub struct ClassDef {
    pub name: &'static str,
    pub superclass: Option<&'static str>,
    pub tags: &'static [&'static str],
    /// Inherited properties whose default differs in this class.
    pub defaults: &'static [(&'static str, DefaultFn)],
    pub properties: &'static [PropertyDef],
    pub functions: &'static [FunctionDef],
    pub events: &'static [EventDef],
    pub callbacks: &'static [FunctionDef],
}

pub struct EnumDef {
    pub name: &'static str,
    pub items: &'static [(&'static str, i32)],
}

/// A type name: an identifier, or a string when it is not one (`"string?"`).
macro_rules! text {
    ($name:ident) => {
        stringify!($name)
    };
    ($name:literal) => {
        $name
    };
}

macro_rules! opt {
    () => {
        None
    };
    ($value:expr) => {
        Some($value)
    };
}

macro_rules! param {
    ($name:ident : $cat:ident $ty:tt $(= $default:literal)?) => {
        $crate::schema::ParamDef {
            name: stringify!($name),
            category: $crate::ValueCategory::$cat,
            ty: text!($ty),
            default: opt!($($default)?),
        }
    };
}

/// One class. Sections appear in this order: `default`, `prop`, `fn`, `event`, `callback`.
macro_rules! class {
    ($name:ident $(: $superclass:ident)? [$($tag:ident)*] {
        $(default $dname:tt = $dvalue:expr;)*
        $(prop $pname:tt : $pcat:ident $pty:tt in $group:literal [$($ptag:ident)*]
            ($pread:ident $pwrite:ident) [$($flag:ident)*] $(= $pdefault:expr)?;)*
        $(fn $fname:tt ($($fargs:tt)*) -> $fcat:ident $fty:tt [$($ftag:ident)*] ($fread:ident);)*
        $(event $ename:tt ($($eargs:tt)*) [$($etag:ident)*] ($eread:ident);)*
        $(callback $cname:tt ($($cargs:tt)*) -> $ccat:ident $cty:tt [$($ctag:ident)*] ($cread:ident);)*
    }) => {
        $crate::schema::ClassDef {
            name: stringify!($name),
            superclass: opt!($(stringify!($superclass))?),
            tags: &[$(stringify!($tag)),*],
            defaults: &[$((text!($dname), || $dvalue)),*],
            properties: &[$($crate::schema::PropertyDef {
                name: text!($pname),
                category: $crate::ValueCategory::$pcat,
                ty: text!($pty),
                group: $group,
                tags: &[$(stringify!($ptag)),*],
                read: $crate::schema::Security::$pread,
                write: $crate::schema::Security::$pwrite,
                save: $crate::schema::has_flag(&[$(stringify!($flag)),*], stringify!(save)),
                load: $crate::schema::has_flag(&[$(stringify!($flag)),*], stringify!(load)),
                default: opt!($(|| $pdefault)?),
            }),*],
            functions: &[$($crate::schema::FunctionDef {
                name: text!($fname),
                params: params!($($fargs)*),
                returns: ($crate::ValueCategory::$fcat, text!($fty)),
                tags: &[$(stringify!($ftag)),*],
                read: $crate::schema::Security::$fread,
            }),*],
            events: &[$($crate::schema::EventDef {
                name: text!($ename),
                params: params!($($eargs)*),
                tags: &[$(stringify!($etag)),*],
                read: $crate::schema::Security::$eread,
            }),*],
            callbacks: &[$($crate::schema::FunctionDef {
                name: text!($cname),
                params: params!($($cargs)*),
                returns: ($crate::ValueCategory::$ccat, text!($cty)),
                tags: &[$(stringify!($ctag)),*],
                read: $crate::schema::Security::$cread,
            }),*],
        }
    };
}

macro_rules! params {
    ($($name:ident : $cat:ident $ty:tt $(= $default:literal)?),*) => {
        &[$(param!($name : $cat $ty $(= $default)?)),*]
    };
}

/// One `Enum.*` table.
#[allow(unused_macros)]
macro_rules! enumeration {
    ($name:ident { $($item:ident = $value:literal),* $(,)? }) => {
        $crate::schema::EnumDef {
            name: stringify!($name),
            items: &[$((stringify!($item), $value)),*],
        }
    };
}

pub(crate) const fn has_flag(flags: &[&str], wanted: &str) -> bool {
    let mut i = 0;
    while i < flags.len() {
        let (a, b) = (flags[i].as_bytes(), wanted.as_bytes());
        let mut same = a.len() == b.len();
        let mut j = 0;
        while same && j < a.len() {
            same = a[j] == b[j];
            j += 1;
        }
        if same {
            return true;
        }
        i += 1;
    }
    false
}

/// Constructors for default values.
pub mod d {
    use sentez_types::glam::{Mat3, Vec3};
    use sentez_types::*;

    pub fn nil() -> Variant {
        Variant::Nil
    }
    pub fn boolean(v: bool) -> Variant {
        Variant::Bool(v)
    }
    pub fn int(v: i64) -> Variant {
        Variant::Int(v)
    }
    pub fn float(v: f64) -> Variant {
        Variant::Float(v)
    }
    pub fn string(v: &str) -> Variant {
        Variant::String(v.into())
    }
    pub fn content(v: &str) -> Variant {
        Variant::Content(v.into())
    }
    pub fn unsupported(v: &str) -> Variant {
        Variant::Unsupported(v.into())
    }
    pub fn vector2(x: f32, y: f32) -> Variant {
        Variant::Vector2(Vector2::new(x, y))
    }
    pub fn vector3(x: f32, y: f32, z: f32) -> Variant {
        Variant::Vector3(Vector3::new(x, y, z))
    }
    /// `columns` are the rotation matrix columns.
    pub fn cframe(p: [f32; 3], columns: [[f32; 3]; 3]) -> Variant {
        let [a, b, c] = columns.map(Vec3::from_array);
        Variant::CFrame(CFrame {
            position: Vector3::new(p[0], p[1], p[2]),
            rotation: Mat3::from_cols(a, b, c),
        })
    }
    pub fn color(r: f32, g: f32, b: f32) -> Variant {
        Variant::Color3(Color3::new(r, g, b))
    }
    pub fn udim(s: f32, o: i32) -> Variant {
        Variant::UDim(UDim::new(s, o))
    }
    pub fn udim2(xs: f32, xo: i32, ys: f32, yo: i32) -> Variant {
        Variant::UDim2(UDim2::new(xs, xo, ys, yo))
    }
    pub fn item(enum_name: &str, value: i32) -> Variant {
        Variant::Enum(EnumValue::new(enum_name, value))
    }
    pub fn no_ref() -> Variant {
        Variant::Ref(None)
    }
    pub fn material_physics() -> Variant {
        Variant::PhysicalProperties(None)
    }
    pub fn range(min: f32, max: f32) -> Variant {
        Variant::NumberRange(NumberRange::new(min, max))
    }
    /// Keypoints are `(time, value, envelope)`.
    pub fn number_sequence(points: &[(f32, f32, f32)]) -> Variant {
        let keypoints = points
            .iter()
            .map(|&(time, value, envelope)| NumberSequenceKeypoint {
                time,
                value,
                envelope,
            })
            .collect();
        Variant::NumberSequence(NumberSequence { keypoints })
    }
    /// Keypoints are `(time, r, g, b)`.
    pub fn color_sequence(points: &[(f32, f32, f32, f32)]) -> Variant {
        let keypoints = points
            .iter()
            .map(|&(time, r, g, b)| ColorSequenceKeypoint {
                time,
                color: Color3::new(r, g, b),
            })
            .collect();
        Variant::ColorSequence(ColorSequence { keypoints })
    }
    pub fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Variant {
        Variant::Rect(Rect::new(Vector2::new(x0, y0), Vector2::new(x1, y1)))
    }
    pub fn ray(o: [f32; 3], v: [f32; 3]) -> Variant {
        Variant::Ray(Ray::new(
            Vector3::new(o[0], o[1], o[2]),
            Vector3::new(v[0], v[1], v[2]),
        ))
    }
    pub fn faces(bits: u8) -> Variant {
        Variant::Faces(Faces(bits))
    }
    pub fn axes(bits: u8) -> Variant {
        Variant::Axes(Axes(bits))
    }
}

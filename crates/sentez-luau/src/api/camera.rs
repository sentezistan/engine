//! `Camera` projection between world space and viewport pixels.

use super::arguments::{number, opt_number, vec3};
use super::Registry;
use crate::datatypes::{LRay, LVector3};
use crate::instance::InstanceRef;
use mlua::{IntoLuaMulti, Lua, MultiValue};
use sentez_types::{names, CFrame, Ray, Variant, Vector3};
use std::sync::OnceLock;

type R = mlua::Result<MultiValue>;

#[derive(serde::Deserialize)]
struct Limits {
    fov_min: f32,
    fov_max: f32,
}

#[derive(serde::Deserialize)]
struct CameraConfig {
    play: Limits,
}

fn limits() -> &'static Limits {
    static LIMITS: OnceLock<Limits> = OnceLock::new();
    LIMITS.get_or_init(|| {
        toml::from_str::<CameraConfig>(include_str!("../../../../data/config/engine/camera.toml"))
            .expect("camera settings")
            .play
    })
}

pub(crate) struct Lens {
    pub cframe: CFrame,
    half: [f32; 2],
    focal: f32,
}

fn lens(this: &InstanceRef) -> Lens {
    let dm = this.shared.dm.borrow();
    from_camera(&dm, this.id)
}

pub(crate) fn from_camera(dm: &sentez_dom::DataModel, id: sentez_types::InstanceId) -> Lens {
    let size = match dm.property(id, names::ViewportSize) {
        Some(Variant::Vector2(v)) => v,
        _ => Default::default(),
    };
    let fov = dm
        .property(id, names::FieldOfView)
        .and_then(|v| v.as_f64())
        .map_or(limits().fov_max, |f| f as f32);
    let half = [size.x / 2.0, size.y / 2.0];
    let angle = fov.clamp(limits().fov_min, limits().fov_max).to_radians();
    Lens {
        cframe: dm
            .property(id, names::CFrame)
            .and_then(|v| v.as_cframe())
            .unwrap_or_default(),
        half,
        focal: half[1] / (angle / 2.0).tan(),
    }
}

fn world_to_viewport(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let point = vec3(&args, 0, "WorldToViewportPoint")?;
    let (point, visible) = project(&lens(this), point);
    (LVector3(point), visible).into_lua_multi(lua)
}

pub(crate) fn project(l: &Lens, point: Vector3) -> (Vector3, bool) {
    let p = l.cframe.point_to_object(point);
    let depth = -p.z;
    let u = l.half[0] + p.x * l.focal / depth;
    let v = l.half[1] - p.y * l.focal / depth;
    let visible =
        depth > 0.0 && (0.0..l.half[0] * 2.0).contains(&u) && (0.0..l.half[1] * 2.0).contains(&v);
    (Vector3::new(u, v, depth), visible)
}

fn viewport_to_ray(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let u = number(&args, 0, "ViewportPointToRay")?;
    let v = number(&args, 1, "ViewportPointToRay")?;
    let depth = opt_number(&args, 2, "ViewportPointToRay", 0.0)?;
    let l = lens(this);
    let direction = l
        .cframe
        .vector_to_world(Vector3::new(u - l.half[0], l.half[1] - v, -l.focal))
        .unit();
    let origin = l.cframe.position + direction * depth;
    LRay(Ray::new(origin, direction)).into_lua_multi(lua)
}

pub fn register(r: &mut Registry) {
    r.method(names::Camera, "WorldToViewportPoint", world_to_viewport);
    r.method(names::Camera, "WorldToScreenPoint", world_to_viewport);
    r.method(names::Camera, "ViewportPointToRay", viewport_to_ray);
    r.method(names::Camera, "ScreenPointToRay", viewport_to_ray);
}

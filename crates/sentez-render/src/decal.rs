//! `Decal` and `Texture` as textured quads on Part faces, shared by every backend.

use crate::scene::{shape_of, Shape};
use sentez_dom::DataModel;
use sentez_types::glam::{Vec2, Vec3};
use sentez_types::{names, Color3, InstanceId, Variant};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct Surface {
    pub id: InstanceId,
    /// The Part carrying the face.
    pub host: InstanceId,
    /// World corners as seen from outside: top left, top right, bottom right, bottom left.
    pub corners: [Vec3; 4],
    pub normal: Vec3,
    pub uv: [Vec2; 4],
    pub image: String,
    pub color: Color3,
    pub alpha: f32,
    /// Colour of the face underneath; `None` when the host is fully transparent.
    pub host_color: Option<Color3>,
    pub zindex: i64,
    /// Drawn after the transparent pass because the host is transparent itself.
    pub late: bool,
}

/// Corner order of the two triangles that cover [`Surface::corners`].
pub const TRIANGLES: [[usize; 3]; 2] = [[0, 1, 2], [0, 2, 3]];

#[derive(Clone, Copy, Debug)]
pub struct Tiling {
    pub studs: Vec2,
    pub offset: Vec2,
}

/// Outward normal, image right and image down of a face, in the Part's local space.
pub fn face_axes(face: &str) -> Option<(Vec3, Vec3, Vec3)> {
    Some(match face {
        "Right" => (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
        "Left" => (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
        "Back" => (Vec3::Z, Vec3::X, Vec3::NEG_Y),
        "Front" => (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
        "Top" => (Vec3::Y, Vec3::X, Vec3::Z),
        "Bottom" => (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
        _ => return None,
    })
}

/// Texture coordinates of a `width` x `height` stud face. Without tiling the image is stretched;
/// with tiling it repeats from the face's top left corner.
pub fn uvs(width: f32, height: f32, tiling: Option<Tiling>) -> [Vec2; 4] {
    let (from, to) = match tiling {
        Some(t) => (
            t.offset / t.studs,
            (t.offset + Vec2::new(width, height)) / t.studs,
        ),
        None => (Vec2::ZERO, Vec2::ONE),
    };
    [from, Vec2::new(to.x, from.y), to, Vec2::new(from.x, to.y)]
}

fn number(dm: &DataModel, id: InstanceId, name: &str) -> f32 {
    dm.property(id, name)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32
}

/// The quad `id` draws, or `None` when it is not a visible Decal on a box-shaped Part.
pub(crate) fn extract(dm: &DataModel, id: InstanceId, assets: Option<&Path>) -> Option<Surface> {
    if !dm.is_a(id, names::Decal) {
        return None;
    }
    let host = dm.parent(id)?;
    if !dm.is_a(host, names::BasePart)
        || dm.is_a(host, names::Terrain)
        || crate::mesh_part::asset_for(dm, host, assets).is_some()
        || shape_of(dm, host) != Shape::Block
    {
        return None;
    }
    let image = match dm.property(id, names::Texture) {
        Some(Variant::Content(v) | Variant::String(v)) if !v.is_empty() => v,
        _ => return None,
    };
    // A face fades with the part the camera hides.
    let alpha = ((1.0 - number(dm, id, names::Transparency))
        * (1.0 - number(dm, host, names::LocalTransparencyModifier)))
    .clamp(0.0, 1.0);
    if alpha <= 0.0 {
        return None;
    }
    let face = dm.property(id, names::Face)?.as_enum_value()?;
    let face = dm.db().enum_info("NormalId")?.by_value(face)?.name.clone();
    let (normal, right, down) = face_axes(&face)?;
    let cframe = dm.property(host, names::CFrame)?.as_cframe()?;
    let size = dm.property(host, names::Size)?.as_vector3()?.to_glam();
    let tiling = dm.is_a(id, names::Texture).then(|| Tiling {
        studs: Vec2::new(
            number(dm, id, names::StudsPerTileU),
            number(dm, id, names::StudsPerTileV),
        ),
        offset: Vec2::new(
            number(dm, id, names::OffsetStudsU),
            number(dm, id, names::OffsetStudsV),
        ),
    });
    if tiling.is_some_and(|t| t.studs.min_element() <= 0.0) {
        return None;
    }
    let affine = cframe.to_affine();
    let normal_world = affine.transform_vector3(normal).normalize_or_zero();
    let lift = normal_world * crate::style::style().surface.lift;
    let corner = |r: f32, d: f32| {
        let local = (normal + right * r + down * d) * size / 2.0;
        affine.transform_point3(local) + lift
    };
    Some(Surface {
        id,
        host,
        corners: [
            corner(-1.0, -1.0),
            corner(1.0, -1.0),
            corner(1.0, 1.0),
            corner(-1.0, 1.0),
        ],
        normal: normal_world,
        uv: uvs(right.abs().dot(size), down.abs().dot(size), tiling),
        image,
        color: dm
            .property(id, names::Color3)
            .and_then(|v| v.as_color3())
            .unwrap_or(Color3::new(1.0, 1.0, 1.0)),
        alpha,
        host_color: dm
            .property(host, names::Color)
            .and_then(|v| v.as_color3())
            .filter(|_| number(dm, host, names::Transparency) < 1.0),
        zindex: number(dm, id, names::ZIndex) as i64,
        late: number(dm, host, names::Transparency) > 0.0,
    })
}

/// The file behind `project://…`. Unknown schemes and paths leaving `assets` give `None`.
pub(crate) fn project_file(id: &str, assets: Option<&Path>) -> Option<PathBuf> {
    let name = id.strip_prefix(sentez_types::text::get("render_sky_images.project"))?;
    let root = assets?;
    if root.is_symlink() {
        return None;
    }
    let root = root.canonicalize().ok()?;
    let path = root.join(name).canonicalize().ok()?;
    (path.starts_with(root) && path.is_file()).then_some(path)
}

/// Decodes an embedded or project image. Unknown schemes and paths leaving `assets` give `None`.
pub fn load_image(id: &str, assets: Option<&Path>) -> Option<image::DynamicImage> {
    if let Some(builtin) = crate::BUILTINS.iter().find(|x| x.0 == id) {
        return image::load_from_memory(builtin.2).ok();
    }
    let path = project_file(id, assets)?;
    let mut reader = image::ImageReader::open(path)
        .ok()?
        .with_guessed_format()
        .ok()?;
    let mut limit = image::Limits::default();
    let side = crate::style::style().surface.max_image_side;
    limit.max_image_width = Some(side);
    limit.max_image_height = Some(side);
    reader.limits(limit);
    reader.decode().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn baseplate_place() -> DataModel {
        let templates = sentez_project::templates::builtin();
        let t = templates.iter().find(|t| t.name == "Baseplate").unwrap();
        sentez_project::templates::instantiate(sentez_reflection::embedded(), t).unwrap()
    }

    #[test]
    fn tiles_repeat_by_studs_and_shift_by_offset() {
        let tiling = Tiling {
            studs: Vec2::new(16.0, 8.0),
            offset: Vec2::new(4.0, 0.0),
        };
        let uv = uvs(64.0, 32.0, Some(tiling));
        assert_eq!(uv[0], Vec2::new(0.25, 0.0));
        assert_eq!(uv[2], Vec2::new(4.25, 4.0));
        assert_eq!(uvs(64.0, 32.0, None)[2], Vec2::ONE);
    }

    #[test]
    fn every_face_is_a_right_handed_view_from_outside() {
        for face in ["Right", "Top", "Back", "Left", "Bottom", "Front"] {
            let (normal, right, down) = face_axes(face).unwrap();
            assert_eq!(down.cross(right), normal, "{face}");
        }
    }

    #[test]
    fn baseplate_template_surfaces_resolve_to_images_on_the_top_faces() {
        let dm = baseplate_place();
        let scene = crate::extract(&dm);
        assert_eq!(scene.surfaces.len(), 2);
        for s in &scene.surfaces {
            let image = load_image(&s.image, None).expect("embedded image");
            assert!(image.color().has_alpha(), "{}", s.image);
            assert!(s.normal.y > 0.0);
        }
        let plate = &scene.surfaces[0];
        let plate = if plate.image.ends_with("baseplate.png") {
            plate
        } else {
            &scene.surfaces[1]
        };
        assert_eq!(plate.uv[2] - plate.uv[0], Vec2::splat(128.0));
    }

    #[test]
    fn a_decal_survives_an_invisible_part_and_follows_its_own_transparency() {
        let mut dm = baseplate_place();
        let ws = dm.find_service(names::Workspace).unwrap();
        let spawn = dm
            .find_first_child(ws, names::SpawnLocation, false)
            .unwrap();
        let decal = dm.find_first_child_of_class(spawn, names::Decal).unwrap();
        dm.set_property(spawn, names::Transparency, Variant::Float(1.0))
            .unwrap();
        assert!(extract(&dm, decal, None).is_some_and(|s| s.late));
        dm.set_property(decal, names::Transparency, Variant::Float(1.0))
            .unwrap();
        assert!(extract(&dm, decal, None).is_none());
    }
}

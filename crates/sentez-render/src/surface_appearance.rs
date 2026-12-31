//! Per-instance material overrides leave shared geometry and embedded maps intact.
use sentez_dom::DataModel;
use sentez_types::{glam::Vec3, names as n, InstanceId};

pub(crate) fn material(
    dm: &DataModel,
    id: InstanceId,
) -> (Vec3, Option<String>, crate::skinned::PbrOverrides) {
    let appearance = dm.find_first_child_of_class(id, n::SurfaceAppearance);
    let tint = appearance
        .and_then(|a| dm.property(a, n::Color)?.as_color3())
        .map_or(Vec3::ONE, |c| Vec3::new(c.r, c.g, c.b));
    let content = |owner, name| {
        let value = dm.property(owner, name)?;
        value.as_str().filter(|s| !s.is_empty()).map(str::to_owned)
    };
    let channel = |legacy, modern| {
        let owner = appearance?;
        content(owner, legacy).or_else(|| content(owner, modern))
    };
    let map = channel(n::ColorMap, n::ColorMapContent)
        .or_else(|| content(id, n::TextureID))
        .or_else(|| content(id, n::TextureContent));
    let maps = crate::skinned::PbrOverrides {
        normal: channel(n::NormalMap, n::NormalMapContent),
        roughness: channel(n::RoughnessMap, n::RoughnessMapContent),
        metalness: channel(n::MetalnessMap, n::MetalnessMapContent),
    };
    (tint, map, maps)
}

#[test]
fn overrides_are_local_and_removable() {
    use sentez_types::{Color3, Variant};
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let mesh = dm.create(n::MeshPart).unwrap();
    let other = dm.create(n::MeshPart).unwrap();
    let child = dm.create(n::SurfaceAppearance).unwrap();
    dm.set_parent(child, Some(mesh)).unwrap();
    dm.set_property(mesh, n::TextureID, Variant::Content("base.png".into()))
        .unwrap();
    dm.set_property(child, n::ColorMap, Variant::Content("local.png".into()))
        .unwrap();
    dm.set_property(child, n::Color, Variant::Color3(Color3::new(1., 0., 0.)))
        .unwrap();
    assert_eq!(
        material(&dm, mesh),
        (Vec3::X, Some("local.png".into()), Default::default())
    );
    assert_eq!(material(&dm, other), (Vec3::ONE, None, Default::default()));
    for key in [
        n::ColorMapContent,
        n::NormalMapContent,
        n::RoughnessMapContent,
        n::MetalnessMapContent,
    ] {
        dm.set_property(child, key, Variant::Content(format!("{key}.png")))
            .unwrap();
    }
    assert_eq!(material(&dm, mesh).1.as_deref(), Some("local.png"));
    dm.set_property(child, n::ColorMap, Variant::Content(String::new()))
        .unwrap();
    let (_, color, maps) = material(&dm, mesh);
    assert_eq!(color.as_deref(), Some("ColorMapContent.png"));
    assert_eq!(maps.normal.as_deref(), Some("NormalMapContent.png"));
    assert_eq!(maps.roughness.as_deref(), Some("RoughnessMapContent.png"));
    assert_eq!(maps.metalness.as_deref(), Some("MetalnessMapContent.png"));
    dm.set_parent(child, None).unwrap();
    assert_eq!(
        material(&dm, mesh),
        (Vec3::ONE, Some("base.png".into()), Default::default())
    );
}

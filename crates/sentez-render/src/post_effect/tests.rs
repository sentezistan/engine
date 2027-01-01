use super::*;
use sentez_types::Variant;

#[test]
fn lighting_uses_first_enabled_effect_and_tracks_edits() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let lighting = dm.get_service(n::Lighting).unwrap();
    let a = dm.create(n::BloomEffect).unwrap();
    let b = dm.create(n::BloomEffect).unwrap();
    let lens = dm.create(n::DepthOfFieldEffect).unwrap();
    for id in [a, b, lens] {
        dm.set_parent(id, Some(lighting)).unwrap();
    }
    dm.set_property(a, n::Enabled, Variant::Bool(false))
        .unwrap();
    dm.set_property(b, n::Threshold, Variant::Float(1.5))
        .unwrap();
    dm.set_property(lens, n::NearIntensity, Variant::Float(5.))
        .unwrap();
    dm.set_property(lighting, n::Brightness, Variant::Float(0.))
        .unwrap();
    let mut cache = crate::scene::Extractor::default();
    let mut scene = cache.extract(&dm);
    assert_eq!(scene.environment.sunlight, 0.);
    assert_eq!(scene.environment.bloom.unwrap().threshold, 1.5);
    assert_eq!(scene.environment.focus.unwrap().near, 1.);
    dm.set_property(b, n::Enabled, Variant::Bool(false))
        .unwrap();
    dm.set_parent(lens, None).unwrap();
    cache.refresh(&dm, &mut scene);
    assert!(scene.environment.bloom.is_none() && scene.environment.focus.is_none());
}

#[test]
fn sun_rays_follow_enabled_and_clamp_strength() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let lighting = dm.get_service(n::Lighting).unwrap();
    let rays = dm.create(n::SunRaysEffect).unwrap();
    dm.set_property(rays, n::Intensity, Variant::Float(5.))
        .unwrap();
    dm.set_parent(rays, Some(lighting)).unwrap();
    assert_eq!(read(&dm, Some(lighting)).rays.unwrap().intensity, 1.);
    dm.set_property(rays, n::Enabled, Variant::Bool(false))
        .unwrap();
    assert!(read(&dm, Some(lighting)).rays.is_none());
}

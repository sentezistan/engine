use super::*;
use crate::scene::Extractor;
use sentez_types::{Color3, Variant};
use std::hash::{DefaultHasher, Hasher};

#[test]
fn scene_refresh_uses_last_atmosphere_then_restores_lighting_fog() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let lighting = dm.get_service(n::Lighting).unwrap();
    let red = Variant::Color3(Color3::new(1., 0., 0.));
    dm.set_property(lighting, n::FogColor, red.clone()).unwrap();
    dm.set_property(lighting, n::OutdoorAmbient, red).unwrap();
    dm.set_property(lighting, n::FogStart, Variant::Float(25.))
        .unwrap();
    dm.set_property(lighting, n::FogEnd, Variant::Float(10.))
        .unwrap();
    let a = dm.create(n::Atmosphere).unwrap();
    let b = dm.create(n::Atmosphere).unwrap();
    dm.set_property(a, n::Density, Variant::Float(0.25))
        .unwrap();
    dm.set_property(b, n::Density, Variant::Float(2.)).unwrap();
    for id in [a, b] {
        dm.set_parent(id, Some(lighting)).unwrap();
    }
    let mut extractor = Extractor::default();
    let mut scene = extractor.extract(&dm);
    assert_eq!(scene.environment.outdoor.y, 0.);
    assert!(matches!(
        scene.environment.air,
        Air::Atmosphere { density: 1., .. }
    ));
    let key = |env: &crate::scene::Environment| {
        let mut state = DefaultHasher::new();
        env.hash_into(&mut state);
        state.finish()
    };
    let before = key(&scene.environment);
    dm.set_property(b, n::Haze, Variant::Float(3.)).unwrap();
    extractor.refresh(&dm, &mut scene);
    assert_ne!(before, key(&scene.environment));
    dm.set_parent(b, None).unwrap();
    extractor.refresh(&dm, &mut scene);
    assert!(matches!(
        scene.environment.air,
        Air::Atmosphere { density: 0.25, .. }
    ));
    dm.set_parent(a, None).unwrap();
    extractor.refresh(&dm, &mut scene);
    assert_eq!(
        scene.environment.air,
        Air::Fog {
            start: 25.,
            end: 25.,
            color: Vec3::X
        }
    );
}

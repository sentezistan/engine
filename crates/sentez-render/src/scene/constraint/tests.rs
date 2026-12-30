use super::*;
use crate::scene::{extract, Extractor};

#[test]
fn catenary_matches_known_arc_and_vertical_fold() {
    let mut points = Vec::new();
    // y = cosh(x) - cosh(1), spanning x = -1 to x = 1.
    rope::interior(-Vec3::X, Vec3::X, 2.0 * 1_f32.sinh(), |p| points.push(p));
    let middle = points[points.len() / 2];
    assert!(middle.distance(Vec3::Y * (1.0 - 1_f32.cosh())) < 1e-5);
    points.clear();
    rope::interior(Vec3::ZERO, Vec3::Y * 4., 10., |p| points.push(p));
    assert_eq!(points, [Vec3::NEG_Y * 3.]);
}

#[test]
fn slack_rope_is_symmetric_when_endpoints_swap() {
    let path = |a, b| {
        let mut points = vec![a];
        rope::interior(a, b, 10., |p| points.push(p));
        points.push(b);
        points
    };
    for end in [
        Vec3::new(3., 4., 1.),
        Vec3::new(0.01, 4., 0.),
        Vec3::new(0.4, 4., 0.),
    ] {
        let forward = path(Vec3::ZERO, end);
        let reverse = path(end, Vec3::ZERO);
        assert_eq!(forward.len(), reverse.len());
        for (a, b) in forward.iter().zip(reverse.iter().rev()) {
            assert!(a.distance(*b) < 1e-4);
        }
        let length: f32 = forward.windows(2).map(|w| w[0].distance(w[1])).sum();
        assert!((length - 10.).abs() < 0.02, "{length}");
    }
}

#[test]
fn visible_links_follow_their_hosts_even_when_physics_is_disabled() {
    let mut dm = DataModel::new(sentez_reflection::embedded());
    let ws = dm.find_service(n::Workspace).unwrap();
    let mut host = || {
        let part = dm.create(n::Part).unwrap();
        dm.set_parent(part, Some(ws)).unwrap();
        let at = dm.create(n::Attachment).unwrap();
        dm.set_parent(at, Some(part)).unwrap();
        (part, at)
    };
    let (anchor, first) = host();
    let (body, second) = host();
    let position = |x| Variant::CFrame(CFrame::from_position(Vector3::new(x, 0.0, 0.0)));
    dm.set_property(anchor, n::CFrame, position(0.0)).unwrap();
    dm.set_property(body, n::CFrame, position(6.0)).unwrap();
    let mut cache = Extractor::default();
    let mut scene = extract(&dm);
    for class in [n::RopeConstraint, n::RodConstraint, n::SpringConstraint] {
        let id = dm.create(class).unwrap();
        dm.set_parent(id, Some(anchor)).unwrap();
        for (key, value) in [
            (n::Attachment0, Variant::Ref(Some(first))),
            (n::Attachment1, Variant::Ref(Some(second))),
            (n::Visible, Variant::Bool(true)),
            (n::Enabled, Variant::Bool(false)),
            (n::Thickness, Variant::Float(0.25)),
        ] {
            dm.set_property(id, key, value).unwrap();
        }
        if class == n::RopeConstraint {
            dm.set_property(id, n::Length, Variant::Float(10.0))
                .unwrap();
        } else if class == n::SpringConstraint {
            dm.set_property(id, n::Coils, Variant::Float(32.0)).unwrap();
        }
        cache.refresh(&dm, &mut scene);
        let links: Vec<_> = scene.parts.iter().filter(|p| p.id == id).collect();
        assert_eq!(scene.parts.len(), extract(&dm).parts.len());
        assert!(!links.is_empty());
        assert!(links.iter().all(|p| p.size.y == 0.25));
        if class == n::RopeConstraint {
            assert!(links.iter().any(|p| p.cframe.position.y < -1.0));
            let length: f32 = links.iter().map(|p| p.size.x).sum();
            assert!((length - 10.0).abs() < 0.01);
            dm.set_property(id, n::WinchTarget, Variant::Float(3.0))
                .unwrap();
            dm.set_property(id, n::WinchEnabled, Variant::Bool(true))
                .unwrap();
            cache.refresh(&dm, &mut scene);
            assert_eq!(scene.parts.iter().filter(|p| p.id == id).count(), 1);
            dm.set_property(id, n::WinchEnabled, Variant::Bool(false))
                .unwrap();
            dm.set_property(body, n::CFrame, position(10.0)).unwrap();
            cache.refresh(&dm, &mut scene);
            assert_eq!(scene.parts.iter().filter(|p| p.id == id).count(), 1);
        } else if class == n::SpringConstraint {
            assert_eq!(links.len(), 32 * GEOMETRY.spring_segments_per_turn as usize);
        } else {
            assert_eq!(links.len(), 1);
        }
        dm.set_property(id, n::Visible, Variant::Bool(false))
            .unwrap();
        cache.refresh(&dm, &mut scene);
        assert!(scene.parts.iter().all(|p| p.id != id));
        dm.set_property(id, n::Visible, Variant::Bool(true))
            .unwrap();
        dm.set_property(id, n::Attachment1, Variant::Ref(None))
            .unwrap();
        cache.refresh(&dm, &mut scene);
        assert!(scene.parts.iter().all(|p| p.id != id));
    }
}

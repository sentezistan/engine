use super::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

#[test]
fn precise_collision_rejects_partial_and_out_of_range_faces() {
    let cfg = Config::load();
    let points = [Point::origin(); 3];
    for indices in [&[0, 1, 2, 0][..], &[0, 1, 3]] {
        assert!(decompose(&points, indices, &cfg).is_none());
    }
}

#[test]
fn cache_reuses_hot_sizes_and_recomputes_evicted_geometry() {
    let calls = Arc::new(AtomicUsize::new(0));
    let count = calls.clone();
    let mut hulls = Hulls::default();
    hulls.install(Box::new(move |_, size, _, _| {
        count.fetch_add(1, Ordering::Relaxed);
        let mut vertices = Vec::new();
        for x in [0., size.x] {
            for y in [0., size.y] {
                for z in [0., size.z] {
                    vertices.push(Vector3::new(x, y, z));
                }
            }
        }
        Some(CollisionMesh {
            vertices,
            indices: vec![],
        })
    }));
    let asset = MeshKey {
        content: "cube".into(),
        precise: false,
    };
    let mut cfg = Config::load();
    cfg.mesh_cache_entries = 2;
    for width in [1., 2., 1., 3., 1., 2.] {
        let size = Vector3::new(width, 1., 1.);
        let props = hulls.shape(&asset, size, &cfg).unwrap().unit;
        assert!((props.mass() - width).abs() < 1e-4);
        assert!((props.local_com.x - width / 2.).abs() < 1e-4);
        let inertia = props.principal_inertia();
        let expected_trace = width * (width * width + 2.) / 6.;
        assert!((inertia.sum() - expected_trace).abs() < 1e-3);
    }
    assert_eq!(calls.load(Ordering::Relaxed), 4);
    assert_eq!(hulls.cache.len(), 2);
}

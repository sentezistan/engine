//! Unit meshes (extent -0.5..0.5) as polygon lists. Normals are derived per draw, so winding
//! does not matter.

use crate::scene::Shape;
use crate::style::style;
use sentez_types::glam::Vec3;
use serde::Deserialize;
use std::f32::consts::TAU;
use std::sync::OnceLock;

pub struct Mesh {
    pub verts: Vec<Vec3>,
    pub faces: Vec<Vec<usize>>,
}

#[derive(Deserialize)]
struct Spec {
    verts: Vec<[f32; 3]>,
    faces: Vec<Vec<usize>>,
}

#[derive(Deserialize)]
struct UnitMeshes {
    extent: f32,
    block: Spec,
    wedge: Spec,
}

fn unit_meshes() -> &'static UnitMeshes {
    static C: OnceLock<UnitMeshes> = OnceLock::new();
    C.get_or_init(|| {
        toml::from_str(include_str!("../../../data/config/engine/unit_meshes.toml"))
            .expect("unit_meshes.toml is valid")
    })
}

fn polyhedron(spec: &Spec) -> Mesh {
    let extent = unit_meshes().extent;
    Mesh {
        verts: spec.verts.iter().map(|&v| Vec3::from(v) * extent).collect(),
        faces: spec.faces.clone(),
    }
}

fn block() -> Mesh {
    polyhedron(&unit_meshes().block)
}

fn wedge() -> Mesh {
    polyhedron(&unit_meshes().wedge)
}

/// Roblox cylinders run along the X axis.
fn cylinder(n: usize) -> Mesh {
    let e = unit_meshes().extent;
    let mut verts = Vec::new();
    for i in 0..n {
        let a = i as f32 / n as f32 * TAU;
        let (s, c) = a.sin_cos();
        verts.push(Vec3::new(-e, c * e, s * e));
        verts.push(Vec3::new(e, c * e, s * e));
    }
    let mut faces = vec![
        (0..n).map(|i| i * 2).collect(),
        (0..n).map(|i| i * 2 + 1).collect(),
    ];
    for i in 0..n {
        let j = (i + 1) % n;
        faces.push(vec![i * 2, i * 2 + 1, j * 2 + 1, j * 2]);
    }
    Mesh { verts, faces }
}

fn sphere(rings: usize, segs: usize) -> Mesh {
    let e = unit_meshes().extent;
    let mut verts = vec![Vec3::new(0.0, e, 0.0)];
    for r in 1..rings {
        let phi = r as f32 / rings as f32 * TAU / 2.0;
        for s in 0..segs {
            let th = s as f32 / segs as f32 * TAU;
            verts.push(Vec3::new(phi.sin() * th.cos(), phi.cos(), phi.sin() * th.sin()) * e);
        }
    }
    verts.push(Vec3::new(0.0, -e, 0.0));
    let bottom = verts.len() - 1;
    let ring = |r: usize, s: usize| 1 + (r - 1) * segs + s % segs;
    let mut faces = Vec::new();
    for s in 0..segs {
        faces.push(vec![0, ring(1, s), ring(1, s + 1)]);
        faces.push(vec![bottom, ring(rings - 1, s + 1), ring(rings - 1, s)]);
    }
    for r in 1..rings - 1 {
        for s in 0..segs {
            faces.push(vec![
                ring(r, s),
                ring(r + 1, s),
                ring(r + 1, s + 1),
                ring(r, s + 1),
            ]);
        }
    }
    Mesh { verts, faces }
}

pub fn unit_mesh(shape: Shape) -> &'static Mesh {
    struct Meshes {
        block: Mesh,
        ball: Mesh,
        cylinder: Mesh,
        wedge: Mesh,
    }
    static MESHES: OnceLock<Meshes> = OnceLock::new();
    let m = MESHES.get_or_init(|| {
        let s = &style().mesh;
        Meshes {
            block: block(),
            ball: sphere(s.sphere_rings, s.sphere_segments),
            cylinder: cylinder(s.cylinder_segments),
            wedge: wedge(),
        }
    });
    match shape {
        Shape::Block => &m.block,
        Shape::Ball => &m.ball,
        Shape::Cylinder => &m.cylinder,
        Shape::Wedge => &m.wedge,
    }
}

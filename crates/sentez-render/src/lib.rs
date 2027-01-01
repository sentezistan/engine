//! Rendering, split so the GPU backend can replace the reference one without touching callers.
//!
//! * `scene`   — DataModel → `Scene` (what to draw). Backend-agnostic.
//! * `camera`  — Studio-style fly camera, projection, picking rays.
//! * `mesh`    — unit meshes for Block / Ball / Cylinder / Wedge.
//! * `raster`  — reference backend: `Scene` + `Camera` → depth-sorted screen polygons that any
//!   2D painter (egui today) can draw. The wgpu backend (roadmap M1) consumes the
//!   same `Scene` and `Camera`.
//! * `depth`  — reference backend with a depth buffer, shadow map, sky and supersampling; renders
//!   a `Scene` to an RGBA image on the CPU (headless, deterministic, used for screenshots).
//! * `gpu`    — (feature `gpu`) the wgpu backend: depth, PBR materials, sun shadow, sky, MSAA,
//!   transparency, Neon / Glass behaviour. Same `Scene` and `Camera`.
//! * `pick`    — ray / oriented-box tests for selection.
//! * `surface` — `Decal` / `Texture` quads, their tiling and image loading.
//! * `gui`     — (feature `egui`) paints the screen GUI laid out by `sentez_dom::gui`.
//! * `egui_paint` — (feature `egui`) draws a rasterized scene with an egui `Painter`.
//! * `style`   — viewport look loaded from `data/theme/viewport.toml`.

mod bone;
pub mod camera;
mod character;
pub mod clip_export;
pub mod cull;
pub mod decal;
pub mod depth;
#[cfg(feature = "egui")]
pub mod egui_paint;
#[cfg(feature = "gpu")]
pub mod gpu;
#[cfg(feature = "egui")]
pub mod gui;
#[cfg(feature = "egui")]
mod image_cache;
mod image_store;
pub use image_store::shared_image;
mod resource;
mod atmosphere;
mod lighting;
mod post_effect;
pub mod mesh;
mod mesh_part;
mod mesh_pose;
mod mesh_stream;
mod surface_appearance;
pub use bone::{bone_world, frames as bone_frames};
pub mod pick;
pub mod raster;
pub mod scene;
pub mod skinned;
pub mod sky;
pub mod style;
#[cfg(feature = "gpu")]
mod wedge_part;

pub use camera::Camera;
pub use character::{
    asset_status as character_asset_status, natural_size as character_natural_size,
};
pub use mesh_part::{
    cache_mesh, cached_color_maps, cached_material_maps, mesh_byte_limit, mesh_collision_points,
    mesh_details, mesh_extent, model_extensions, prepare_mesh, prepare_project_import,
    prepare_project_mesh, unitless_model, MapKind, PreparedMesh,
};
pub use raster::{rasterize, ScreenPoly};
pub use scene::{extract, extract_with, DrawPart, Extractor, Scene, Shape};
pub use style::{style, Style};

pub static BUILTINS: &[(&str, &str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/catalog.rs"));

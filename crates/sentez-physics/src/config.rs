//! Physics tuning loaded from `data/config/engine/physics.toml`.

use serde::Deserialize;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct MaterialProps {
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
}

#[derive(Debug, Deserialize)]
pub struct Config {
    pub minimum_density: f32,
    pub mesh_box_fidelity: String,
    pub mesh_precise_fidelity: String,
    pub mesh_decomposition_resolution: u32,
    pub mesh_decomposition_parts: u32,
    pub mesh_triangle_budget: usize,
    pub mesh_hull_vertices: usize,
    pub mesh_cache_entries: usize,
    pub step_hz: f64,
    pub motor_velocity_gain: f32,
    pub link_epsilon: f32,
    pub rod_correction_gain: f32,
    pub rope_contact_slop: f32,
    pub winch_response_range: [f32; 2],
    pub max_substeps_per_frame: u32,
    pub max_collision_groups: usize,
    pub default_group: String,
    pub terrain_class: String,
    pub wedge_classes: Vec<String>,
    pub no_collision_classes: Vec<String>,
    pub shape_enum: String,
    pub material_enum: String,
    pub default_material: MaterialProps,
    pub joint_classes: HashMap<String, String>,
    pub material: HashMap<String, MaterialProps>,
}

impl Config {
    pub fn load() -> Self {
        toml::from_str(include_str!("../../../data/config/engine/physics.toml"))
            .expect("physics.toml is valid")
    }

    pub fn material_props(&self, name: &str) -> MaterialProps {
        self.material
            .get(name)
            .copied()
            .unwrap_or(self.default_material)
    }
}

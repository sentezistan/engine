#[derive(serde::Deserialize)]
pub struct Measurement {
    pub height: u32,
    pub width: u32,
    pub part_counts: Vec<usize>,
    pub frames: usize,
    pub physics_frame_limit: usize,
    pub spacing: f32,
    pub eye_height_ratio: f32,
    pub eye_height_offset: f32,
    pub eye_depth_offset: f32,
    pub yaw_frequency: f32,
    pub yaw_amplitude: f32,
    pub pitch_magnitude: f32,
    pub physics_hz: f64,
    pub extraction_samples: usize,
    pub shade_count: usize,
    pub shape_period: usize,
    pub material_period: usize,
    pub floor_padding: f32,
    pub part_edge: f32,
    pub shade_step: f32,
    pub shade_base: f32,
    pub green: f32,
    pub glass_transparency: f64,
    pub part_transparency: f64,
    pub brick_slots: Vec<usize>,
    pub free_slot: usize,
    pub ball_slot: usize,
    pub height_levels: usize,
    pub anchor_period: usize,
    pub snapshot_height: u32,
    pub snapshot_width: u32,
    pub smoothing: f32,
    pub compact_from: u64,
    pub idle_samples: usize,
    pub snapshot_hz: f64,
    pub background: (f32, f32, f32),
    pub area_epsilon: f32,
}

embedded_toml!(
    measurement,
    Measurement,
    "../../../../data/config/studio/measurement.toml"
);

#[test]
fn loads_measurement() {
    let m = measurement();
    assert!(m.extraction_samples > 0 && m.idle_samples > 0);
    assert!(m.snapshot_hz > 0.0 && m.physics_hz > 0.0);
    assert!(m.free_slot < m.anchor_period && m.ball_slot < m.shape_period);
    assert!(m.brick_slots.iter().all(|&slot| slot < m.material_period));
    assert!(m.height_levels > 0 && m.shade_count > 0);
}

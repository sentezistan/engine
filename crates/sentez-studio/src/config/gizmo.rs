use serde::Deserialize;

#[derive(Deserialize)]
pub struct GizmoColors {
    pub axis_x: crate::config::Rgb,
    pub axis_y: crate::config::Rgb,
    pub axis_z: crate::config::Rgb,
    pub hover: crate::config::Rgb,
    pub guide: crate::config::Rgb,
    pub pivot_ring: crate::config::Rgb,
    pub pivot_dot: crate::config::Rgb,
    pub readout_fill: crate::config::Rgb,
    pub readout_stroke: crate::config::Rgb,
    pub readout_text: crate::config::Rgb,
}

#[derive(Deserialize)]
pub struct MoveStyle {
    pub arrow_px: f32,
    pub gap_px: f32,
    pub line_width: f32,
    pub head_length: f32,
    pub head_half_width: f32,
}

#[derive(Deserialize)]
pub struct ScaleStyle {
    pub handle_px: f32,
    pub gap_px: f32,
    pub line_width: f32,
    pub ball_radius: f32,
    pub ball_hit_slack: f32,
    pub min_size: f32,
}

#[derive(Deserialize)]
pub struct RotateStyle {
    pub ring_px: f32,
    pub segments: usize,
    pub width: f32,
    pub width_hover: f32,
    pub sector_alpha: f32,
    pub spoke_width: f32,
    pub tick_inner: f32,
    pub unit: String,
}

#[derive(Deserialize)]
pub struct HitStyle {
    pub center_px: f32,
    pub shaft_px: f32,
    pub direct_head_px: f32,
    pub direct_ball_px: f32,
    pub direct_ring_px: f32,

    pub distance_px: f32,
}

#[derive(Deserialize)]
pub struct PivotStyle {
    pub ring_radius: f32,
    pub dot_radius: f32,
}

#[derive(Deserialize)]
pub struct ReadoutStyle {
    pub font_px: f32,
    pub offset: [f32; 2],
    pub padding: [f32; 2],
    pub rounding: f32,
}

#[derive(Deserialize)]
pub struct GizmoDefaults {
    pub move_step: f32,
    pub rotate_step: f32,
    pub scale_step: f32,
    pub snap_enabled: bool,
    pub pivot: String,
}

#[derive(Deserialize)]
pub struct JointStyle {
    pub segments: usize,
    pub ambient: f32,
    pub link_width: f32,
    pub link: (u8, u8, u8, u8),
    pub disabled_link: (u8, u8, u8, u8),
    pub attachment: (u8, u8, u8, u8),
    pub primary: (u8, u8, u8, u8),
    pub secondary: (u8, u8, u8, u8),
    pub bone: (u8, u8, u8, u8),
    pub selected_bone: (u8, u8, u8, u8),
    pub joint: (u8, u8, u8, u8),
    pub selected_joint: (u8, u8, u8, u8),
    pub radius: f32,
    pub joint_radius: f32,
    pub selected_radius: f32,
    pub pick_attachment: f32,
    pub pick_joint: f32,
    pub pick_link: f32,
    pub collar_offset: f32,
    pub collar_limit: f32,
    pub collar_width: f32,
    pub collar_min: f32,
    pub collar_max: f32,
    pub arrow_start: f32,
    pub arrow_end: f32,
    pub head_length: f32,
    pub shaft_width: f32,
    pub head_width: f32,
}
#[derive(Deserialize)]
pub struct GizmoConfig {
    pub joints: JointStyle,
    pub colors: GizmoColors,
    #[serde(rename = "move")]
    pub move_tool: MoveStyle,
    pub scale: ScaleStyle,
    pub rotate: RotateStyle,
    pub hit: HitStyle,
    pub pivot: PivotStyle,
    pub readout: ReadoutStyle,
    pub defaults: GizmoDefaults,
}

embedded_toml!(
    gizmo,
    GizmoConfig,
    "../../../../data/config/studio/gizmo.toml"
);

impl GizmoColors {
    pub fn axis(&self, axis: usize) -> crate::config::Rgb {
        [self.axis_x, self.axis_y, self.axis_z][axis]
    }
}

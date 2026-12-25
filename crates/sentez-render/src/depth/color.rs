use sentez_types::glam::Vec3;

const GAMMA: f32 = 2.2;

pub fn to_linear(c: [u8; 3]) -> Vec3 {
    srgb_to_linear(Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32) / 255.0)
}

pub fn srgb_to_linear(c: Vec3) -> Vec3 {
    Vec3::new(c.x.powf(GAMMA), c.y.powf(GAMMA), c.z.powf(GAMMA))
}

pub fn linear_to_srgb8(c: Vec3) -> [u8; 3] {
    let enc = |v: f32| (v.clamp(0.0, 1.0).powf(1.0 / GAMMA) * 255.0).round() as u8;
    [enc(c.x), enc(c.y), enc(c.z)]
}

/// Linear-light coverage that lands on the same colour as compositing `alpha` in sRGB, which is
/// how decals look in Studio. `host` and `texel` are linear intensities.
pub fn linear_alpha(host: f32, texel: f32, alpha: f32) -> f32 {
    if (texel - host).abs() <= f32::EPSILON {
        return alpha;
    }
    let (from, to) = (host.powf(1.0 / GAMMA), texel.powf(1.0 / GAMMA));
    let mixed = (from + (to - from) * alpha).powf(GAMMA);
    ((mixed - host) / (texel - host)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_faint_white_decal_stays_faint_on_a_dark_part() {
        let srgb = |v: f32| (v / 255.0).powf(GAMMA);
        let host = srgb(26.0);
        let coverage = linear_alpha(host, 1.0, 12.0 / 255.0);
        let seen = (host + (1.0 - host) * coverage).powf(1.0 / GAMMA) * 255.0;
        assert!((seen - (26.0 + 229.0 * 12.0 / 255.0)).abs() < 0.5, "{seen}");
        assert!(linear_alpha(host, 1.0, 0.0) < 1e-6);
        assert!((linear_alpha(host, 1.0, 1.0) - 1.0).abs() < 1e-6);
    }
}

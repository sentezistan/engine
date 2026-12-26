//! The BrickColor palette and the mapping between `BasePart.BrickColor` and `Color`.

use sentez_types::Color3;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct BrickColorChoice {
    pub name: String,
    pub number: i64,
    pub rgb: (u8, u8, u8),
}

pub fn palette() -> &'static [BrickColorChoice] {
    #[derive(Deserialize)]
    struct Palette {
        brick_color: Vec<BrickColorChoice>,
    }
    static PALETTE: std::sync::LazyLock<Palette> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!(
            "../../../data/config/engine/brick_colors.toml"
        ))
        .unwrap_or_else(|e| panic!("{e}"))
    });
    &PALETTE.brick_color
}

/// The palette number closest to `color`, as Studio shows for any colour.
pub(crate) fn nearest(color: Color3) -> Option<i64> {
    let [r, g, b] = color.to_rgb8();
    palette()
        .iter()
        .min_by_key(|c| {
            let square = |a: u8, b: u8| u32::from(a.abs_diff(b)) * u32::from(a.abs_diff(b));
            square(c.rgb.0, r) + square(c.rgb.1, g) + square(c.rgb.2, b)
        })
        .map(|c| c.number)
}

pub(crate) fn color(number: i64) -> Option<Color3> {
    let (r, g, b) = palette().iter().find(|c| c.number == number)?.rgb;
    Some(Color3::from_rgb(r, g, b))
}

#[cfg(test)]
mod tests;

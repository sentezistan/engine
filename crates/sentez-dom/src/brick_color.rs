//! The BrickColor palette and the mapping between `BasePart.BrickColor` and `Color`.

use sentez_types::Color3;
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct BrickColorChoice {
    pub name: String,
    pub number: i64,
    pub rgb: (u8, u8, u8),
}

impl BrickColorChoice {
    pub fn color(&self) -> Color3 {
        Color3::from_rgb(self.rgb.0, self.rgb.1, self.rgb.2)
    }
}

#[derive(Deserialize)]
struct Palette {
    fallback: i64,
    constructors: BTreeMap<String, i64>,
    brick_color: Vec<BrickColorChoice>,
}

struct Index {
    data: Palette,
    numbers: HashMap<i64, usize>,
    names: HashMap<String, usize>,
    exact: HashMap<(u8, u8, u8), usize>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let data: Palette = toml::from_str(include_str!(
        "../../../data/config/engine/brick_colors.toml"
    ))
    .expect("invalid palette");
    let mut numbers = HashMap::new();
    let mut names = HashMap::new();
    let mut exact = HashMap::new();
    for (i, c) in data.brick_color.iter().enumerate() {
        assert!(numbers.insert(c.number, i).is_none());
        names.entry(c.name.clone()).or_insert(i);
        let key = c.rgb;
        let current = exact.entry(key).or_insert(i);
        if c.number < data.brick_color[*current].number {
            *current = i;
        }
    }
    assert!(numbers.contains_key(&data.fallback));
    assert!(data.constructors.values().all(|n| numbers.contains_key(n)));
    Index {
        data,
        numbers,
        names,
        exact,
    }
});

pub fn palette() -> &'static [BrickColorChoice] {
    &INDEX.data.brick_color
}

pub fn constructors() -> &'static BTreeMap<String, i64> {
    &INDEX.data.constructors
}

pub fn fallback() -> i64 {
    INDEX.data.fallback
}

pub fn index_of(number: i64) -> Option<usize> {
    INDEX.numbers.get(&number).copied()
}

pub fn by_number(number: i64) -> Option<&'static BrickColorChoice> {
    index_of(number).map(|i| &palette()[i])
}

/// Unknown IDs retain their stored number but display the configured fallback swatch.
pub fn resolve(number: i64) -> &'static BrickColorChoice {
    by_number(number).unwrap_or_else(|| &palette()[INDEX.numbers[&fallback()]])
}

pub fn by_name(name: &str) -> Option<&'static BrickColorChoice> {
    INDEX.names.get(name).map(|&i| &palette()[i])
}

/// Exact palette values bypass the distance search. Ties prefer the lower number.
pub fn nearest(color: Color3) -> i64 {
    let index = &*INDEX;
    let choices = &index.data.brick_color;
    let [r, g, b] = color.to_rgb8();
    if let Some(&i) = index.exact.get(&(r, g, b)) {
        if choices[i].color() == color {
            return choices[i].number;
        }
    }
    let mut best = index.data.fallback;
    let mut distance = f32::INFINITY;
    for entry in choices {
        let c = entry.color();
        let delta = (c.r - color.r).abs() + (c.g - color.g).abs() + (c.b - color.b).abs();
        if delta < distance || (delta == distance && entry.number < best) {
            best = entry.number;
            distance = delta;
        }
    }
    best
}

#[cfg(test)]
mod tests;

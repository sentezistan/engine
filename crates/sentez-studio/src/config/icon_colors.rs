use serde::Deserialize;

#[derive(Deserialize)]
struct Group {
    color: crate::config::Rgb,
    icons: Vec<String>,
}

#[derive(Deserialize)]
pub struct IconColors {
    default: crate::config::Rgb,
    group: Vec<Group>,
}

embedded_toml!(
    icon_colors,
    IconColors,
    "../../../../data/theme/icon_colors.toml"
);

pub fn ribbon_icon_color(icon: &str) -> crate::config::Rgb {
    let cfg = icon_colors();
    cfg.group
        .iter()
        .find(|g| g.icons.iter().any(|i| i == icon))
        .map_or(cfg.default, |g| g.color)
}

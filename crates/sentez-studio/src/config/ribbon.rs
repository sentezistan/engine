use serde::Deserialize;

#[derive(Deserialize)]
pub struct RunType {
    pub label: String,
    pub action: String,
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Deserialize)]
pub struct TopRow {
    pub assistant: RunType,
    pub run_types: Vec<RunType>,
}

#[derive(Deserialize)]
pub struct Snap {
    pub move_suffix: String,
    pub move_decimals: usize,
    pub rotate_suffix: String,
    pub mode_icon: String,
}

#[derive(Deserialize, Default)]
pub struct Item {
    pub kind: Option<String>,
    pub icon: Option<String>,
    pub label: Option<String>,
    pub action: Option<String>,
    #[serde(default)]
    pub dropdown: bool,
    #[serde(default)]
    pub disabled: bool,
}

#[derive(Deserialize)]
pub struct Tab {
    pub name: String,
    pub item: Vec<Item>,
}

#[derive(Deserialize)]
pub struct Ribbon {
    pub top_row: TopRow,
    pub snap: Snap,
    pub tab: Vec<Tab>,
}

embedded_toml!(ribbon, Ribbon, "../../../../data/config/studio/ribbon.toml");

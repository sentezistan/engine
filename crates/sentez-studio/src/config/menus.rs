use serde::Deserialize;

#[derive(Deserialize, Default)]
pub struct MenuItem {
    pub label: Option<String>,
    pub shortcut: Option<String>,
    pub action: Option<String>,
    pub dynamic: Option<String>,
    #[serde(default)]
    pub separator: bool,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub sub: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct Menu {
    pub name: String,
    #[serde(default)]
    pub item: Vec<MenuItem>,
}

#[derive(Deserialize)]
pub struct Menus {
    pub menu: Vec<Menu>,
}

impl Menus {
    /// Every leaf item of every menu, submenus flattened.
    pub fn leaves(&self) -> Vec<&MenuItem> {
        fn walk<'a>(items: &'a [MenuItem], out: &mut Vec<&'a MenuItem>) {
            for i in items {
                if i.sub.is_empty() {
                    out.push(i);
                } else {
                    walk(&i.sub, out);
                }
            }
        }
        let mut out = Vec::new();
        for m in &self.menu {
            walk(&m.item, &mut out);
        }
        out
    }
}

pub fn menus() -> &'static Menus {
    static MENUS: std::sync::LazyLock<Menus> = std::sync::LazyLock::new(|| {
        let mut menus: Menus =
            toml::from_str(include_str!("../../../../data/config/studio/menus.toml"))
                .expect(stringify!(Menus));
        fn labels(items: &mut [MenuItem]) {
            for item in items {
                if let (Some(step), Some(label)) = (
                    item.action
                        .as_deref()
                        .and_then(|s| s.strip_prefix("grid."))
                        .and_then(|v| v.parse::<f32>().ok()),
                    &mut item.label,
                ) {
                    *label = label.replace("{}", &crate::units::meters(step).to_string());
                }
                labels(&mut item.sub);
            }
        }
        for menu in &mut menus.menu {
            labels(&mut menu.item);
        }
        menus
    });
    &MENUS
}

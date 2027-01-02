//! Data-driven UI configuration loaded from `data/`. Nothing visual is hard-coded in Rust.

macro_rules! embedded_toml {
    ($name:ident, $ty:ty, $path:literal) => {
        pub fn $name() -> &'static $ty {
            static CELL: std::sync::OnceLock<$ty> = std::sync::OnceLock::new();
            CELL.get_or_init(|| {
                toml::from_str(include_str!($path)).expect(concat!($path, " is valid"))
            })
        }
    };
}

mod assistant;
mod class_icons;
mod editor_defaults;
mod explorer;
mod gizmo;
mod home;
mod icon_colors;
mod insertables;
mod layout;
mod measurement;
mod menus;
mod panel_metrics;
pub(crate) mod project_settings;
mod properties;
mod property_editors;
mod ribbon;
mod script_editor;
mod script_types;
mod settings;
mod shortcuts;
mod syntax;
mod theme;
mod ui_text;
#[cfg(test)]
mod validate;
mod viewport_metrics;
mod widget_metrics;
mod window;

pub use assistant::{assistant, AssistantProtocol};
pub use class_icons::class_icon;
pub use editor_defaults::editor_defaults;
pub use explorer::explorer;
pub use gizmo::gizmo;
pub use home::home;
pub use icon_colors::ribbon_icon_color;
pub use insertables::{insert_rules, insertables};
pub use layout::{layout, recovery_labels, status_bar_shown, PanelSpec};
pub use measurement::measurement;
pub use menus::{menus, MenuItem};
pub use panel_metrics::panel_metrics;
pub use properties::{properties_layout, SliderSpec};
pub use property_editors::property_editors;
pub use ribbon::ribbon;
pub use script_editor::{script_editor, Rgb};
pub use script_types::script_types;
pub use settings::settings_labels;
pub use shortcuts::extra_shortcuts;
pub use syntax::{syntax, SyntaxColors};
pub use theme::theme;
pub use ui_text::{ui_text, AssetTool};
pub use viewport_metrics::{viewport_metrics, GuiAction};
pub use widget_metrics::widget_metrics;

#[cfg(test)]
pub use class_icons::all_icon_names;
pub use window::window;

//! `ScreenGui`: which screens are live, their order and their inset.

use super::*;

/// The `ScreenGui`s on screen: the local player's copies while playing, `StarterGui` otherwise.
pub fn screens(dm: &DataModel, playing: bool) -> Vec<InstanceId> {
    let container = if playing {
        dm.find_service(names::Players)
            .and_then(|players| match dm.property(players, names::LocalPlayer) {
                Some(Variant::Ref(player)) => player,
                _ => None,
            })
            .and_then(|player| dm.find_first_child_of_class(player, names::PlayerGui))
    } else {
        dm.find_service(names::StarterGui)
    };
    let mut found = Vec::new();
    if let Some(container) = container {
        collect(dm, container, names::ScreenGui, &mut found);
    }
    found
}

pub(super) fn is_global(dm: &DataModel, gui: InstanceId) -> bool {
    dm.property(gui, names::ZIndexBehavior)
        .and_then(|v| v.as_enum_value())
        .and_then(|v| dm.db().enum_info("ZIndexBehavior")?.by_value(v))
        .is_some_and(|item| item.name == "Global")
}

#[derive(serde::Deserialize)]
pub(super) struct Player {
    pub(super) gui: Gui,
}

#[derive(serde::Deserialize)]
pub(super) struct Gui {
    pub(super) top_inset: f32,
    pub(super) corner_segments: u16,
    canvas_work_limit: usize,
    text_size_cap: u16,
    headless_size: [f32; 2],
    small_caps_scale: f32,
    pub(super) drag_scroll: f32,
    pub(super) layout_slack: f32,
}

pub(super) fn settings() -> &'static Player {
    static SETTINGS: std::sync::LazyLock<Player> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!("../../../../data/config/player/player.toml")).expect("gui")
    });
    &SETTINGS
}

/// Straight segments used to draw one rounded corner.
pub fn corner_segments() -> u16 {
    settings().gui.corner_segments
}

/// Maximum cell and paint operation pairs per rectangular composite.
pub fn canvas_work_limit() -> usize {
    settings().gui.canvas_work_limit
}

/// Upper bound for scaled text in logical pixels.
pub fn text_size_cap() -> u16 {
    settings().gui.text_size_cap.max(1)
}

/// Logical viewport for runs without a window.
pub fn headless_size() -> Vector2 {
    let [width, height] = settings().gui.headless_size;
    Vector2::new(width, height)
}

pub fn small_caps_scale() -> f32 {
    settings().gui.small_caps_scale
}

pub fn screen_frame(dm: &DataModel, gui: InstanceId, mut screen: Rect) -> Rect {
    // Older places omit this property and use the entire viewport.
    if matches!(
        dm.instance(gui)
            .and_then(|i| i.props.get(names::IgnoreGuiInset)),
        Some(Variant::Bool(false))
    ) {
        screen.min.y = settings().gui.top_inset.min(screen.max.y).max(0.);
    }
    screen
}

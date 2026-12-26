//! Brings a popped-out window back when its saved place is on no monitor.

use egui::{pos2, vec2, Rect};

/// `on_screen` answers `None` when the platform cannot tell; the place is then kept and
/// left to the window manager. A negative position on a connected monitor is valid.
pub(super) fn placed(
    saved: Rect,
    main: Option<Rect>,
    on_screen: impl Fn(Rect) -> Option<bool>,
) -> Rect {
    let cfg = crate::config::window();
    // Only the title bar matters: that is what the user drags the window back with.
    let grab = Rect::from_min_size(saved.min, vec2(saved.width(), cfg.caption_height));
    // Windows parks minimized windows here, and an older layout may have saved it.
    let parked = saved.min.x <= cfg.parked_position || saved.min.y <= cfg.parked_position;
    if !parked && on_screen(grab) != Some(false) {
        return saved;
    }
    let origin = main.map_or(pos2(0., 0.), |r| r.min);
    Rect::from_min_size(
        origin + egui::Vec2::from(cfg.popout_rescue_offset),
        saved.size(),
    )
}

#[cfg(windows)]
pub(super) fn on_monitor(rect: Rect, pixels_per_point: f32) -> Option<bool> {
    #[repr(C)]
    struct WinRect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[link(name = "user32")]
    extern "system" {
        fn MonitorFromRect(rect: *const WinRect, flags: u32) -> isize;
    }
    let px = |v: f32| (v * pixels_per_point) as i32;
    let rect = WinRect {
        left: px(rect.min.x),
        top: px(rect.min.y),
        right: px(rect.max.x),
        bottom: px(rect.max.y),
    };
    // SAFETY: the pointer is a live, correctly laid out RECT that the call only reads.
    Some(unsafe { MonitorFromRect(&rect, 0) } != 0)
}

#[cfg(not(windows))]
pub(super) fn on_monitor(_: Rect, _: f32) -> Option<bool> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_negative_positions_and_rescues_lost_windows() {
        // A second monitor to the left of the primary one.
        let monitors = [
            Rect::from_min_size(pos2(0., 0.), vec2(1920., 1080.)),
            Rect::from_min_size(pos2(-1920., 0.), vec2(1920., 1080.)),
        ];
        let seen = |r: Rect| Some(monitors.iter().any(|m| m.intersects(r)));
        let main = Some(Rect::from_min_size(pos2(100., 100.), vec2(1280., 720.)));
        let size = vec2(360., 240.);
        let left = Rect::from_min_size(pos2(-1500., 40.), size);
        assert_eq!(placed(left, main, seen), left);
        for lost in [pos2(5000., 40.), pos2(-5000., 40.), pos2(-32000., -32000.)] {
            let moved = placed(Rect::from_min_size(lost, size), main, seen);
            assert!(monitors[0].contains_rect(moved), "{moved:?}");
            assert_eq!(moved.size(), size);
        }
        let unknown = Rect::from_min_size(pos2(5000., 40.), size);
        assert_eq!(placed(unknown, main, |_| None), unknown);
    }
}

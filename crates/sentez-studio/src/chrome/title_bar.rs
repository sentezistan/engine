//! The title bar: menus, the place name and, with the Studio's own frame, the window controls.

use super::StateFn;
use crate::config::{self, window};
use crate::ui::rgb;
use crate::ui::widgets::{menu_bar, window_buttons, window_buttons_width, window_drag_area};
use egui::{Align2, FontId, Frame, Margin, TopBottomPanel};

/// `menus` is off on the Home screen. Returns the chosen menu action.
pub fn title_bar(
    ctx: &egui::Context,
    menus: Option<StateFn>,
    title: &str,
    custom: bool,
) -> Option<String> {
    // A system frame already has a caption; only the menus remain.
    if !custom && menus.is_none() {
        return None;
    }
    let w = window();
    let t = config::theme();
    let mut action = None;
    TopBottomPanel::top("title_bar")
        .exact_height(w.caption_height)
        .show_separator_line(false)
        .frame(
            Frame::none()
                .fill(rgb(t.colors.menu_bar))
                .inner_margin(Margin::symmetric(w.margin[0], w.margin[1])),
        )
        .show(ctx, |ui| {
            let left = ui.cursor().left();
            let mut end = left;
            if let Some(state) = menus {
                let (chosen, menus_end) = menu_bar(ui, state);
                action = chosen;
                end = menus_end;
            }
            if !custom {
                return;
            }
            window_buttons(ui);
            let screen = ui.ctx().screen_rect();
            let free = egui::Rect::from_min_max(
                egui::pos2(end, screen.top()),
                egui::pos2(
                    screen.right() - window_buttons_width(),
                    screen.top() + w.caption_height,
                ),
            );
            window_drag_area(ui, free);
            let font = FontId::proportional(t.metrics.font_size);
            let color = rgb(t.colors.text);
            let galley = ui
                .painter()
                .layout_no_wrap(title.to_owned(), font.clone(), color);
            let room = free.shrink2(egui::vec2(w.title_gap, 0.0));
            // Centred on the window, pushed aside only when the menus need the space.
            let half = galley.size().x / 2.0;
            let x = screen
                .center()
                .x
                .min(room.right() - half)
                .max(room.left() + half);
            ui.painter().with_clip_rect(free).text(
                egui::pos2(x, free.center().y),
                Align2::CENTER_CENTER,
                title,
                font,
                color,
            );
        });
    action
}

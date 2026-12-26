//! Controls of the Studio's own title bar: minimise/maximise/close, drag area and edge resize.

use crate::config::{self, window};
use crate::ui::rgb;
use egui::{
    pos2, vec2, viewport::ResizeDirection, Context, CursorIcon, PointerButton, Pos2, Rect, Sense,
    Stroke, Ui, ViewportCommand,
};

fn maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

fn toggle_maximize(ctx: &Context) {
    ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized(ctx)));
}

/// Width the three buttons take at the right edge of the title bar.
pub fn window_buttons_width() -> f32 {
    let w = window();
    w.button_width * [&w.minimize, &w.maximize, &w.close].len() as f32
}

/// Draws the buttons in the window's top right corner. Close goes through the viewport's close
/// request, so unsaved work is still asked about.
pub fn window_buttons(ui: &Ui) {
    let w = window();
    let colors = &config::theme().colors;
    let ctx = ui.ctx();
    let screen = ctx.screen_rect();
    let painter = ui.painter().with_clip_rect(screen);
    let restore = maximized(ctx);
    let labels = [
        &w.minimize,
        if restore { &w.restore } else { &w.maximize },
        &w.close,
    ];
    for (index, label) in labels.into_iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(
                screen.right() - window_buttons_width() + index as f32 * w.button_width,
                screen.top(),
            ),
            vec2(w.button_width, w.caption_height),
        );
        let response = ui.interact(rect, ui.id().with(("caption", index)), Sense::click());
        let hot = response.hovered() || response.is_pointer_button_down_on();
        let close = index == 2;
        if hot {
            let fill = if close {
                w.close_hover
            } else {
                colors.hover_bg
            };
            painter.rect_filled(rect, 0.0, rgb(fill));
        }
        let color = rgb(if hot && close {
            w.close_icon_hover
        } else {
            colors.text
        });
        let stroke = Stroke::new(w.icon_stroke, color);
        let icon = Rect::from_center_size(rect.center(), vec2(w.icon_side, w.icon_side));
        match index {
            0 => {
                painter.hline(icon.x_range(), icon.center().y, stroke);
            }
            1 => {
                let mut front = icon;
                if restore {
                    let o = w.restore_offset;
                    front.min.y += o;
                    front.max.x -= o;
                    let back = front.translate(vec2(o, -o));
                    painter.line_segment([pos2(back.left(), front.top()), back.left_top()], stroke);
                    painter.line_segment([back.left_top(), back.right_top()], stroke);
                    painter.line_segment([back.right_top(), back.right_bottom()], stroke);
                    painter.line_segment(
                        [back.right_bottom(), pos2(front.right(), back.bottom())],
                        stroke,
                    );
                }
                painter.rect_stroke(front, 0.0, stroke);
            }
            _ => {
                painter.line_segment([icon.left_top(), icon.right_bottom()], stroke);
                painter.line_segment([icon.left_bottom(), icon.right_top()], stroke);
            }
        }
        if response.on_hover_text(label).clicked() {
            ctx.send_viewport_cmd(match index {
                0 => ViewportCommand::Minimized(true),
                1 => ViewportCommand::Maximized(!restore),
                _ => ViewportCommand::Close,
            });
        }
    }
}

/// Blank title bar area: drag moves the window (with the system's snapping), double click
/// maximises.
pub fn window_drag_area(ui: &Ui, rect: Rect) {
    if !rect.is_positive() {
        return;
    }
    let response = ui.interact(rect, ui.id().with("window-drag"), Sense::click_and_drag());
    if response.double_clicked() {
        toggle_maximize(ui.ctx());
    } else if response.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

fn edge(screen: Rect, p: Pos2, border: f32) -> Option<(ResizeDirection, CursorIcon)> {
    use CursorIcon as C;
    use ResizeDirection as D;
    let r = screen.shrink(border);
    Some(
        match (
            p.x < r.left(),
            p.x > r.right(),
            p.y < r.top(),
            p.y > r.bottom(),
        ) {
            (true, _, true, _) => (D::NorthWest, C::ResizeNorthWest),
            (_, true, true, _) => (D::NorthEast, C::ResizeNorthEast),
            (true, _, _, true) => (D::SouthWest, C::ResizeSouthWest),
            (_, true, _, true) => (D::SouthEast, C::ResizeSouthEast),
            (true, ..) => (D::West, C::ResizeWest),
            (_, true, ..) => (D::East, C::ResizeEast),
            (_, _, true, _) => (D::North, C::ResizeNorth),
            (_, _, _, true) => (D::South, C::ResizeSouth),
            _ => return None,
        },
    )
}

/// An undecorated window has no system border, so its edges are handled here.
pub fn window_resize(ctx: &Context) {
    let hit = ctx.input(|i| {
        let view = i.viewport();
        if view.maximized == Some(true)
            || view.fullscreen == Some(true)
            || (i.pointer.any_down() && !i.pointer.primary_pressed())
        {
            return None;
        }
        let p = i.pointer.hover_pos()?;
        edge(i.screen_rect, p, window().resize_border).map(|e| (e, i.pointer.primary_pressed()))
    });
    if let Some(((direction, cursor), pressed)) = hit {
        ctx.set_cursor_icon(cursor);
        if pressed {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_and_corners_resize_and_the_inside_does_not() {
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let at = |x, y| edge(screen, pos2(x, y), 4.0).map(|e| e.0);
        assert_eq!(at(1.0, 1.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(799.0, 300.0), Some(ResizeDirection::East));
        assert_eq!(at(400.0, 599.0), Some(ResizeDirection::South));
        assert_eq!(at(400.0, 300.0), None);
    }
}

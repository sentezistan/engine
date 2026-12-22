use egui::{Context, CursorGrab, PointerButton as B, Pos2, Response, Ui, ViewportCommand as Cmd};
use sentez_render::style;

#[derive(Default)]
pub struct Cursor {
    grab: Option<Grab>,
}

struct Grab {
    start: Pos2,
    anchor: Pos2,
    mode: CursorGrab,
    button: Option<B>,
}

pub struct Drag {
    pub delta: egui::Vec2,
    pub button: Option<B>,
}

impl Cursor {
    pub fn is_grabbed(&self) -> bool {
        self.grab.is_some()
    }

    pub fn release(&mut self, ctx: &Context) {
        if let Some(g) = self.grab.take() {
            ctx.send_viewport_cmd(Cmd::CursorGrab(CursorGrab::None));
            ctx.send_viewport_cmd(Cmd::CursorPosition(g.start));
            ctx.send_viewport_cmd(Cmd::CursorVisible(true));
        }
    }

    pub fn capture(
        &mut self,
        ctx: &Context,
        focused: bool,
        request: Option<(Pos2, Pos2, Option<B>)>,
        pos: Option<Pos2>,
    ) {
        let Some((start, anchor, button)) = request.filter(|_| focused) else {
            self.release(ctx);
            return;
        };
        if self
            .grab
            .as_ref()
            .is_some_and(|g| g.button != button || g.anchor != anchor)
        {
            self.release(ctx);
        }
        let g = self.grab.get_or_insert_with(|| {
            ctx.send_viewport_cmd(Cmd::CursorVisible(false));
            if start != anchor {
                ctx.send_viewport_cmd(Cmd::CursorPosition(anchor));
            }
            ctx.send_viewport_cmd(Cmd::CursorGrab(CursorGrab::Locked));
            Grab {
                start,
                anchor,
                mode: CursorGrab::Locked,
                button,
            }
        });
        if pos.is_some_and(|p| p.distance(g.anchor) * ctx.pixels_per_point() > 1.0) {
            if g.mode == CursorGrab::Locked {
                g.mode = CursorGrab::Confined;
                ctx.send_viewport_cmd(Cmd::CursorGrab(g.mode));
            }
            ctx.send_viewport_cmd(Cmd::CursorPosition(g.anchor));
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
        ctx.request_repaint();
    }

    /// Grabs the cursor while the game asks for a locked `MouseBehavior` (`lock`) or a
    /// right or middle button is dragged inside `resp`; returns the pointer motion while grabbed.
    pub fn pointer(
        &mut self,
        ui: &Ui,
        resp: &Response,
        lock: Option<&str>,
        game: bool,
    ) -> Option<Drag> {
        let cfg = &style().camera;
        let (focused, pos, delta, press, held) = ui.input(|i| {
            let p = &i.pointer;
            let press = i.events.iter().find_map(|e| match e {
                egui::Event::PointerButton {
                    pos,
                    button: B::Secondary | B::Middle,
                    pressed: true,
                    ..
                } if resp.rect.contains(*pos) => Some((
                    *pos,
                    if p.middle_down() {
                        B::Middle
                    } else {
                        B::Secondary
                    },
                )),
                _ => None,
            });
            (
                i.focused && !i.viewport().close_requested(),
                p.latest_pos(),
                p.motion().unwrap_or_else(|| p.delta()),
                press,
                self.grab
                    .as_ref()
                    .and_then(|g| g.button)
                    .is_some_and(|b| p.button_down(b)),
            )
        });
        let locked =
            lock == Some(cfg.lock_center.as_str()) || lock == Some(cfg.lock_current.as_str());
        let request = if locked {
            let start = self
                .grab
                .as_ref()
                .map(|g| g.start)
                .or(pos)
                .unwrap_or(resp.rect.center());
            Some((
                start,
                if lock == Some(cfg.lock_center.as_str()) {
                    resp.rect.center()
                } else {
                    start
                },
                None,
            ))
        } else if held {
            self.grab.as_ref().map(|g| (g.start, g.anchor, g.button))
        } else {
            press
                .filter(|(_, b)| {
                    ui.input(|i| i.pointer.button_down(*b)) && ui.rect_contains_pointer(resp.rect)
                })
                .map(|(p, b)| (p, p, Some(b)))
        };
        let menu = ui.memory(|m| m.any_popup_open() || m.focused().is_some_and(|id| id != resp.id));
        self.capture(ui.ctx(), focused && !(game && menu), request, pos);
        self.grab.as_ref().map(|g| Drag {
            delta,
            button: g.button,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lifecycle() {
        let mut c = Cursor::default();
        let ctx = Context::default();
        let p = Pos2::ZERO;
        let req = Some((p, p, Some(B::Secondary)));
        for lost in [false, true] {
            c.capture(&ctx, true, req, Some(p));
            assert_eq!(c.grab.as_ref().unwrap().mode, CursorGrab::Locked);
            c.capture(&ctx, true, req, Some(egui::pos2(5., 5.)));
            assert_eq!(c.grab.as_ref().unwrap().mode, CursorGrab::Confined);
            c.capture(&ctx, !lost, if lost { req } else { None }, None);
            assert!(c.grab.is_none());
        }
    }
}

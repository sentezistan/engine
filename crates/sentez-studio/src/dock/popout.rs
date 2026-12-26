//! Panels popped out of the dock into their own operating-system windows.

use super::{screen, DockTab};
use crate::config;
use crate::panels::Panels;
use crate::session::EditorSession;
use crate::ui::rgb;
use egui::{CentralPanel, Frame, Margin, ViewportBuilder, ViewportClass, ViewportId};
use egui_dock::DockState;

pub type Windows = std::collections::BTreeMap<String, Option<egui::Rect>>;

/// Draws every popped-out panel; closing its window puts the panel back in the dock.
pub fn show_popped(
    ctx: &egui::Context,
    popped: &mut Windows,
    dock: &mut DockState<DockTab>,
    panels: &mut Panels,
    session: &mut EditorSession,
) {
    let ppp = ctx.pixels_per_point();
    let main = ctx.input(|i| i.viewport().outer_rect);
    popped.retain(|id, bounds| {
        let theme = config::theme();
        let title = panels.title(id, session);
        let mut builder = ViewportBuilder::default()
            .with_title(title.as_str())
            .with_inner_size(theme.metrics.float_size)
            .with_min_inner_size(theme.metrics.float_min);
        if let Some(rect) = bounds {
            *rect = screen::placed(*rect, main, |r| screen::on_monitor(r, ppp));
            builder = builder.with_position(rect.min).with_inner_size(rect.size());
        }
        let frame = Frame::none()
            .fill(rgb(theme.colors.panel))
            .inner_margin(Margin::same(theme.metrics.dock_body_margin));
        let closed = ctx.show_viewport_immediate(
            ViewportId::from_hash_of(("popped-panel", id)),
            builder,
            |ctx, class| {
                let mut open = true;
                if class == ViewportClass::Embedded {
                    egui::Window::new(&title)
                        .open(&mut open)
                        .show(ctx, |ui| panels.show(id, ui, session));
                } else {
                    let minimized = ctx.input(|i| i.viewport().minimized) == Some(true);
                    if let Some(rect) = ctx
                        .input(|i| {
                            let v = i.viewport();
                            Some(egui::Rect::from_min_size(
                                v.outer_rect?.min,
                                v.inner_rect?.size(),
                            ))
                        })
                        .filter(|r| !minimized && r.is_finite() && r.is_positive())
                    {
                        *bounds = Some(rect);
                    }
                    CentralPanel::default()
                        .frame(frame)
                        .show(ctx, |ui| panels.show(id, ui, session));
                    open = !ctx.input(|i| i.viewport().close_requested());
                }
                !open
            },
        );
        if closed {
            dock.push_to_first_leaf(DockTab::Panel(id.clone()));
        }
        !closed
    });
}

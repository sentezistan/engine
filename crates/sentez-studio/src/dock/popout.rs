//! Panels popped out of the dock into their own operating-system windows.

use super::DockTab;
use crate::config;
use crate::panels::Panels;
use crate::session::EditorSession;
use crate::ui::rgb;
use egui::{CentralPanel, Frame, Margin, ViewportBuilder, ViewportClass, ViewportId};
use egui_dock::DockState;

/// Draws every popped-out panel; closing its window puts the panel back in the dock.
pub fn show_popped(
    ctx: &egui::Context,
    popped: &mut Vec<String>,
    dock: &mut DockState<DockTab>,
    panels: &mut Panels,
    session: &mut EditorSession,
) {
    popped.retain(|id| {
        let theme = config::theme();
        let title = panels.title(id, session);
        let builder = ViewportBuilder::default()
            .with_title(title.as_str())
            .with_inner_size(theme.metrics.float_size)
            .with_min_inner_size(theme.metrics.float_min);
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

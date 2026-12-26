use super::{persist, DockTab};
use egui_dock::DockState;

/// Writes the layout whenever it changes and nothing is being dragged.
#[derive(Default)]
pub struct LayoutSaver {
    last: String,
}

impl LayoutSaver {
    pub fn remember(
        &mut self,
        state: &DockState<DockTab>,
        session: &crate::session::EditorSession,
        windows: &super::Windows,
    ) {
        self.last = super::documents::serialize(state, session, windows).unwrap_or_default();
    }

    pub fn tick(
        &mut self,
        ctx: &egui::Context,
        state: &DockState<DockTab>,
        session: &crate::session::EditorSession,
        windows: &super::Windows,
    ) {
        if ctx.input(|i| i.pointer.any_down()) {
            return;
        }
        let Some(now) = super::documents::serialize(state, session, windows) else {
            return;
        };
        if now != self.last && persist::save(&now).is_ok() {
            self.last = now;
        }
    }
}

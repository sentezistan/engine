use super::{DockCommand, DockTab};
use crate::config;
use crate::panels::Panels;
use crate::script_editor;
use crate::session::EditorSession;
use crate::ui::widgets::{dock_tab_context, DockTabAction};
use crate::viewport::Viewport;
use egui::{Frame, Margin, Ui, WidgetText};

pub struct Viewer<'a> {
    pub session: &'a mut EditorSession,
    pub panels: &'a mut Panels,
    pub viewport: &'a mut Viewport,
    pub commands: &'a mut Vec<DockCommand>,
    /// Tabs already in an in-app floating window, which has its own header buttons.
    pub floating: Vec<DockTab>,
}

impl egui_dock::TabViewer for Viewer<'_> {
    type Tab = DockTab;

    fn title(&mut self, tab: &mut DockTab) -> WidgetText {
        let m = &config::theme().metrics;
        match tab {
            DockTab::Viewport => format!("{} {}", m.place_icon, self.session.title()).into(),
            DockTab::Script(id) => {
                let changed = self
                    .session
                    .documents
                    .baseline
                    .get(id)
                    .is_some_and(|b| *b != script_editor::source_of(self.session, *id));
                format!(
                    "{} {} {}",
                    m.script_icon,
                    self.session.dm.borrow().name(*id),
                    if changed { &m.modified_icon } else { "" }
                )
                .into()
            }
            DockTab::Panel(id) => self.panels.title(id, self.session).into(),
        }
    }

    fn id(&mut self, tab: &mut DockTab) -> egui::Id {
        egui::Id::new(&*tab)
    }

    fn ui(&mut self, ui: &mut Ui, tab: &mut DockTab) {
        match tab {
            DockTab::Viewport => self.viewport.show(ui, self.session),
            DockTab::Script(id) => script_editor::show(ui, self.session, *id),
            DockTab::Panel(id) => {
                if !self
                    .floating
                    .iter()
                    .any(|t| matches!(t, DockTab::Panel(f) if f == id))
                    && pop_out_button(ui)
                {
                    self.commands
                        .push(DockCommand::PopOut(DockTab::Panel(id.clone())));
                }
                let margin = Margin::same(config::theme().metrics.dock_body_margin);
                Frame::none()
                    .inner_margin(margin)
                    .show(ui, |ui| self.panels.show(id, ui, self.session));
            }
        }
    }

    fn context_menu(
        &mut self,
        ui: &mut Ui,
        tab: &mut DockTab,
        surface: egui_dock::SurfaceIndex,
        _node: egui_dock::NodeIndex,
    ) {
        let closeable = !matches!(tab, DockTab::Viewport);
        match dock_tab_context(ui, !surface.is_main(), closeable) {
            Some(DockTabAction::Dock) => self.commands.push(DockCommand::Redock(tab.clone())),
            Some(DockTabAction::Float) => self.commands.push(DockCommand::Float(tab.clone())),
            Some(DockTabAction::Close) => {
                self.on_close(tab);
                self.commands.push(DockCommand::Close(tab.clone()));
            }
            None => {}
        }
    }

    fn allowed_in_windows(&self, tab: &mut DockTab) -> bool {
        !matches!(tab, DockTab::Viewport)
    }

    fn closeable(&mut self, tab: &mut DockTab) -> bool {
        !matches!(tab, DockTab::Viewport)
    }

    fn on_close(&mut self, tab: &mut DockTab) -> bool {
        if let DockTab::Script(id) = tab {
            self.session.open_scripts.retain(|s| s != id);
        }
        true
    }

    fn scroll_bars(&self, _tab: &Self::Tab) -> [bool; 2] {
        [false, false]
    }
}

/// The header button left of the panel's close button.
fn pop_out_button(ui: &mut Ui) -> bool {
    let side = config::theme().metrics.dock_tab_bar_height;
    let body = ui.max_rect();
    let rect = egui::Rect::from_min_size(
        egui::pos2(body.right() - side - side, body.top() - side),
        egui::Vec2::splat(side),
    );
    let mut header = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    header.set_clip_rect(rect);
    crate::ui::widgets::icon_button(
        &mut header,
        "external-link",
        side,
        &config::panel_metrics().pop_out_label,
    )
    .clicked()
}

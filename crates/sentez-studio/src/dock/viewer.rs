use super::{DockCommand, DockTab};
use crate::config;
use crate::panels::Panels;
use crate::script_editor;
use crate::session::EditorSession;
use crate::ui::widgets::{dock_tab_context, DockTabAction};
use crate::viewport::Viewport;
use egui::{Frame, Margin, Ui, WidgetText};

pub struct Viewer<'a> {
    pub headers: std::collections::HashMap<String, f32>,
    pub session: &'a mut EditorSession,
    pub panels: &'a mut Panels,
    pub viewport: &'a mut Viewport,
    pub commands: &'a mut Vec<DockCommand>,
    /// Tabs already in an in-app floating window, which has its own header buttons.
    pub floating: Vec<DockTab>,
}

impl Viewer<'_> {
    pub fn headers(
        state: &egui_dock::DockState<DockTab>,
    ) -> std::collections::HashMap<String, f32> {
        state
            .iter_all_nodes()
            .filter_map(|(_, node)| {
                let [DockTab::Panel(id)] = node.tabs()? else {
                    return None;
                };
                Some((id.clone(), node.rect()?.width()))
            })
            .collect()
    }
}

#[test]
fn only_lone_panels_get_headers() {
    use egui_dock::DockState;
    let panel = DockTab::Panel(String::new());
    assert!(Viewer::headers(&DockState::new(vec![panel.clone()])).contains_key(""));
    assert!(Viewer::headers(&DockState::new(vec![DockTab::Viewport])).is_empty());
    assert!(Viewer::headers(&DockState::new(vec![panel, DockTab::Viewport])).is_empty());
}

impl egui_dock::TabViewer for Viewer<'_> {
    type Tab = DockTab;

    fn tab_style_override(
        &self,
        tab: &DockTab,
        global: &egui_dock::TabStyle,
    ) -> Option<egui_dock::TabStyle> {
        let DockTab::Panel(id) = tab else { return None };
        let width = *self.headers.get(id)?;
        let theme = config::theme();
        let mut style = global.clone();
        if theme.metrics.dock_fill_tabs && width.is_finite() && width > 0. {
            style.minimum_width = Some(width);
        }
        for state in [&mut style.active, &mut style.focused] {
            state.bg_fill = crate::ui::rgb(theme.colors.panel_dark);
            state.outline_color = egui::Color32::TRANSPARENT;
            state.rounding = egui::Rounding::ZERO;
        }
        style.active_with_kb_focus = style.active.clone();
        style.focused_with_kb_focus = style.focused.clone();
        style.hline_below_active_tab_name = true;
        Some(style)
    }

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
            DockTab::Viewport => {
                self.viewport.joint_picker = self.panels.properties.joint_picker(self.session);
                self.viewport.show(ui, self.session);
                if let Some(id) = self.viewport.picked_joint.take() {
                    self.panels.properties.accept_joint(self.session, id);
                }
            }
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

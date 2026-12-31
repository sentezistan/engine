//! CLI screen layout without a window or GPU.
use sentez_dom::{gui, DataModel};

#[derive(Default)]
pub struct HeadlessGui {
    context: Option<egui::Context>,
    assets: Option<std::path::PathBuf>,
}

impl HeadlessGui {
    pub fn with_assets(assets: std::path::PathBuf) -> Self {
        Self {
            context: None,
            assets: Some(assets),
        }
    }
    /// Measure StarterGui until the game has created its local PlayerGui.
    pub fn update(&mut self, dm: &mut DataModel) {
        let mut roots = gui::screens(dm, true);
        if roots.is_empty() {
            roots = gui::screens(dm, false);
        }
        if roots.is_empty() {
            return;
        }
        let size = gui::headless_size();
        let ctx = self.context.get_or_insert_with(egui::Context::default);
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(size.x, size.y),
                )),
                ..Default::default()
            },
            |ctx| {
                sentez_render::gui::set_assets(ctx, self.assets.as_deref());
                sentez_render::gui::layout_gui(ctx, dm, &roots, size);
            },
        );
        if matches!(sentez_render::gui::font_revision(ctx), (_, false))
            && !sentez_render::gui::project_fonts(ctx).is_empty()
        {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                sentez_render::gui::layout_gui(ctx, dm, &roots, size);
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sentez_types::{names, Variant};
    #[test]
    fn hidden_labels_publish_before_a_window_exists() {
        let mut dm = DataModel::new(sentez_reflection::embedded());
        let starter = dm.get_service(names::StarterGui).unwrap();
        let screen = dm.create(names::ScreenGui).unwrap();
        dm.set_parent(screen, Some(starter)).unwrap();
        let id = dm.create(names::TextLabel).unwrap();
        dm.set_parent(id, Some(screen)).unwrap();
        dm.set_property(id, names::Visible, Variant::Bool(false))
            .unwrap();
        dm.set_property(id, names::Text, Variant::String("hello".into()))
            .unwrap();
        HeadlessGui::default().update(&mut dm);
        assert!(
            matches!(dm.property(id,names::TextBounds),Some(Variant::Vector2(v)) if v.x>0. && v.y>0.)
        );
    }
}

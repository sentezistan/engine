//! Dockable panels. Add one: a file here with a `show` function, a field in `Panels`, an arm in
//! `show`, and a `[[panel]]` entry in `data/config/studio/layout.toml`.

mod assets;
mod assistant;
mod explorer;
mod output;
pub(crate) mod properties;

pub use explorer::Explorer;
use output::Output;
use properties::Properties;

use crate::config;
use crate::session::EditorSession;

#[derive(Default)]
pub struct Panels {
    pub explorer: Explorer,
    pub(crate) properties: Properties,
    output: Output,
    assistant: assistant::Assistant,
    assets: assets::Assets,
}

#[cfg(test)]
pub fn is_known(id: &str) -> bool {
    matches!(
        id,
        "assistant" | "assets" | "explorer" | "properties" | "output"
    )
}

impl Panels {
    pub(crate) fn focus_search(&mut self, panel: &str) {
        self.explorer.focus_search = panel == "explorer";
        self.properties.focus_search = panel == "properties";
    }
    pub fn finish_import(&mut self, s: &mut EditorSession) {
        self.assets.finish_import(s);
    }
    pub fn import(&mut self, s: &mut EditorSession, ctx: &egui::Context) {
        self.assets.import_file(s, ctx);
    }
    pub fn show(&mut self, id: &str, ui: &mut egui::Ui, s: &mut EditorSession) {
        match id {
            "explorer" => self.explorer.show(ui, s),
            "properties" => self.properties.show(ui, s),
            "assistant" => self.assistant.show(ui, s),
            "assets" => self.assets.show(ui, s),
            "output" => self.output.show(ui, s),
            other => {
                ui.weak(sentez_types::text::fill(
                    "studio_panels.unknown_panel",
                    &[&other],
                ));
            }
        }
    }

    pub fn title(&self, id: &str, s: &EditorSession) -> String {
        if id == "properties" {
            return self.properties.title(s);
        }
        config::layout()
            .iter()
            .find(|p| p.id == id)
            .map_or_else(|| id.to_owned(), |p| p.title.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_layout_panel_has_an_implementation() {
        for p in config::layout() {
            assert!(is_known(&p.id), "layout panel {} has no code", p.id);
        }
    }
}

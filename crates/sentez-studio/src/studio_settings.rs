use crate::{gizmo::Snap, session::EditorSession, settings::RenderSettings};
use serde::{Deserialize, Serialize};
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    move_on: bool,
    rotate_on: bool,
    step: f32,
    scale: f32,
    angle: f32,
    pub stats: bool,
    pub commands: bool,
    /// Use the operating system's title bar instead of the Studio's own.
    pub system_frame: bool,
    #[serde(skip)]
    query: String,
}
impl Default for Preferences {
    fn default() -> Self {
        let s = Snap::default();
        Self {
            move_on: s.move_on,
            rotate_on: s.rotate_on,
            step: s.move_step,
            scale: s.scale_step,
            angle: s.rotate_step,
            stats: false,
            commands: false,
            system_frame: false,
            query: String::new(),
        }
    }
}
impl Preferences {
    fn path() -> Option<std::path::PathBuf> {
        RenderSettings::path()
            .map(|p| p.with_file_name(&crate::config::settings_labels().studio_file))
    }
    /// Whether the window should draw its own title bar.
    pub fn custom_frame(&self) -> bool {
        crate::config::window().custom_frame && !self.system_frame
    }
    /// Read before the window exists, so the first frame already has the right decorations.
    pub fn saved() -> Self {
        crate::settings::load_file(Self::path(), None)
    }
    pub fn load(s: &EditorSession) -> Self {
        let mut prefs: Self = crate::settings::load_file(Self::path(), Some(s));
        prefs.validate(s);
        prefs
    }
    fn validate(&mut self, s: &EditorSession) {
        let d = Snap::default();
        for (v, fallback) in [
            (&mut self.step, d.move_step),
            (&mut self.angle, d.rotate_step),
            (&mut self.scale, d.scale_step),
        ] {
            if !v.is_finite() || *v <= 0.0 {
                s.error(format!(
                    "{}: {v}",
                    crate::config::settings_labels().invalid_step
                ));
                *v = fallback;
            }
        }
    }
    pub fn apply(&mut self, s: &mut EditorSession) {
        self.validate(s);
        s.snap = Snap {
            move_on: self.move_on,
            rotate_on: self.rotate_on,
            move_step: self.step,
            scale_step: self.scale,
            rotate_step: self.angle,
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        crate::settings::save_file(Self::path(), self)
    }
    pub fn show(&mut self, ui: &mut egui::Ui) -> bool {
        ui.add(
            egui::TextEdit::singleline(&mut self.query).hint_text(sentez_types::text::get(
                "studio_studio_settings.search_settings",
            )),
        );
        let terms = &crate::config::settings_labels().search;
        let words = search_words(&self.query);
        if matches_terms(&words, &terms.studio) {
            ui.heading(&crate::config::editor_defaults().window_title);
            ui.checkbox(
                &mut self.commands,
                sentez_types::text::get("studio_studio_settings.show_command_bar_at"),
            );
            ui.checkbox(
                &mut self.system_frame,
                &crate::config::window().system_frame_setting,
            );
        }
        if matches_terms(&words, &terms.diagnostics) {
            ui.heading(sentez_types::text::get(
                "studio_studio_settings.diagnostics",
            ));
            ui.checkbox(
                &mut self.stats,
                sentez_types::text::get("studio_studio_settings.show_viewport_statistics"),
            );
        }
        if matches_terms(&words, &terms.selection) {
            ui.heading(sentez_types::names::Selection);
            ui.checkbox(
                &mut self.move_on,
                sentez_types::text::get("studio_studio_settings.move_and_scale_snap"),
            );
            ui.checkbox(
                &mut self.rotate_on,
                sentez_types::text::get("studio_studio_settings.rotate_snap"),
            );
            let snap = &crate::config::ribbon().snap;
            for (label, v, suffix, scale) in [
                (
                    "Move",
                    &mut self.step,
                    &snap.move_suffix,
                    crate::units::world_to_meters(),
                ),
                (
                    sentez_types::names::Scale,
                    &mut self.scale,
                    &snap.move_suffix,
                    crate::units::world_to_meters(),
                ),
                (
                    sentez_types::names::Rotate,
                    &mut self.angle,
                    &snap.rotate_suffix,
                    1.0,
                ),
            ] {
                ui.horizontal(|ui| {
                    ui.label(label);
                    let mut display = *v * scale;
                    if ui
                        .add(
                            egui::DragValue::new(&mut display)
                                .suffix(suffix.as_str())
                                .speed(crate::config::panel_metrics().preference_speed)
                                .range(
                                    crate::config::panel_metrics().preference_min
                                        ..=crate::config::panel_metrics().preference_max,
                                ),
                        )
                        .changed()
                    {
                        *v = display / scale;
                    }
                });
            }
        }
        matches_terms(&words, &terms.rendering)
    }
}

const COMBINING_DOT_ABOVE: char = '\u{307}';
const DOTLESS_I: char = 'ı';

/// Lower-cases for matching; the Turkish `İ`, `I` and `ı` all fold to a plain `i`.
fn fold(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .filter(|c| *c != COMBINING_DOT_ABOVE)
        .map(|c| if c == DOTLESS_I { 'i' } else { c })
        .collect()
}

fn search_words(query: &str) -> Vec<String> {
    let mut words = vec![String::new()];
    for c in fold(query).chars() {
        if c.is_alphanumeric() {
            words.last_mut().into_iter().for_each(|w| w.push(c));
        } else if c.is_whitespace() || c.is_ascii_punctuation() {
            words.push(String::new());
        }
    }
    words.retain(|w| !w.is_empty());
    words
}

fn matches_terms(words: &[String], terms: &[String]) -> bool {
    words
        .iter()
        .all(|w| terms.iter().any(|t| fold(t).contains(w.as_str())))
}
#[test]
fn preference_roundtrip() {
    let p = Preferences {
        step: 2.5,
        ..Default::default()
    };
    let mut s = EditorSession::new();
    toml::from_str::<Preferences>(&toml::to_string(&p).unwrap())
        .unwrap()
        .apply(&mut s);
    assert_eq!(s.snap.move_step, 2.5);
}
#[test]
fn prefs_invalid_steps() {
    for invalid in [0., -1., f32::NAN] {
        let mut s = EditorSession::new();
        let mut p = Preferences {
            step: invalid,
            angle: invalid,
            scale: invalid,
            ..Default::default()
        };
        p.apply(&mut s);
        assert_eq!(s.snap, Snap::default());
        assert!(!s.log.lines().is_empty());
        p.step = 0.25;
        p.apply(&mut s);
        assert_eq!(s.snap.move_step, 0.25);
    }
}

#[cfg(test)]
mod search_tests {
    use super::*;

    fn sections(query: &str) -> [bool; 4] {
        let terms = &crate::config::settings_labels().search;
        let words = search_words(query);
        [
            matches_terms(&words, &terms.studio),
            matches_terms(&words, &terms.diagnostics),
            matches_terms(&words, &terms.selection),
            matches_terms(&words, &terms.rendering),
        ]
    }

    #[test]
    fn empty_query_shows_everything() {
        assert_eq!(sections(""), [true; 4]);
        assert_eq!(sections("  \t "), [true; 4]);
    }

    #[test]
    fn word_order_does_not_matter() {
        assert_eq!(sections("rotate snap"), sections("snap rotate"));
        assert_eq!(sections("rotate snap"), [false, false, true, false]);
        assert_eq!(sections("  SNAP   Rotate "), [false, false, true, false]);
        assert_eq!(sections("shadow quality"), [false, false, false, true]);
        assert_eq!(sections("quality shadow"), [false, false, false, true]);
    }

    #[test]
    fn words_must_all_match_one_section() {
        assert_eq!(sections("rotate shadow"), [false; 4]);
        assert_eq!(sections("snap"), [false, false, true, false]);
    }

    #[test]
    fn turkish_synonyms_find_their_sections() {
        assert_eq!(sections("çubuğu komut"), [true, false, false, false]);
        assert_eq!(sections("İSTATİSTİK"), [false, true, false, false]);
        assert_eq!(sections("döndür yakalama"), [false, false, true, false]);
        assert_eq!(sections("gölge çözünürlük"), [false, false, false, true]);
    }

    #[test]
    fn turkish_case_pairs_of_i_match_either_way() {
        assert_eq!(sections("AÇILIŞ"), [true, false, false, false]);
        assert_eq!(sections("açılış"), [true, false, false, false]);
        assert_eq!(sections("KARE HIZI"), [false, false, false, true]);
        assert_eq!(sections("kare hizi"), [false, false, false, true]);
        assert_eq!(sections("ISTATISTIK"), [false, true, false, false]);
        assert_eq!(sections("İSTATİSTİK"), [false, true, false, false]);
        assert_eq!(sections("ıstatıstık"), [false, true, false, false]);
        assert_eq!(sections("DIKEY SENKRON"), [false, false, false, true]);
    }

    #[test]
    fn no_match_shows_nothing() {
        assert_eq!(sections("zzzz"), [false; 4]);
    }

    #[test]
    fn show_reports_rendering_visibility_for_reordered_query() {
        let ctx = egui::Context::default();
        for (query, expected) in [("scale render", true), ("vsync zzzz", false)] {
            let mut prefs = Preferences {
                query: query.into(),
                ..Default::default()
            };
            let mut shown = false;
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| shown = prefs.show(ui));
            });
            assert_eq!(shown, expected, "{query}");
        }
    }
}

use super::Rgb;

#[derive(serde::Deserialize)]
pub struct Home {
    pub brand: String,
    pub open_folder: String,
    pub open_file: String,
    pub projects: String,
    pub new_project: String,
    pub title: String,
    pub intro: String,
    pub back: String,
    pub name: String,
    pub placeholder: String,
    pub create: String,
    pub save: String,
    pub search: String,
    pub no_results: String,
    pub refresh: String,
    pub refresh_icon: String,
    pub check: String,
    pub no_preview: String,
    pub no_documents: String,
    pub taken: String,
    pub local: String,
    pub legacy: String,
    pub bg: Rgb,
    pub surface: Rgb,
    pub hover: Rgb,
    pub line: Rgb,
    pub accent: Rgb,
    pub ink: Rgb,
    pub title_color: Rgb,
    pub muted: Rgb,
    pub header: f32,
    pub padding: f32,
    pub inset: f32,
    pub gap: f32,
    pub small: f32,
    pub card: f32,
    pub card_limit: f32,
    pub radius: f32,
    pub selected_stroke: f32,
    pub card_stroke: f32,
    pub thumb_radius: f32,
    pub aspect: f32,
    pub footer: f32,
    pub control: f32,
    pub cta: f32,
    pub search_width: f32,
    pub heading: f32,
    pub body: f32,
    pub small_text: f32,
    pub brand_size: f32,
    pub mark_size: f32,
    pub badge: f32,
    pub form_width: f32,
    pub preview_width: usize,
    pub preview_height: usize,
}

embedded_toml!(home, Home, "../../../../data/theme/home.toml");

#[test]
fn home_and_window_use_the_same_product_name() {
    assert_eq!(
        crate::config::home().brand,
        crate::config::editor_defaults().window_title
    );
}

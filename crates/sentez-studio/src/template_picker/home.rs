use super::*;
use egui::{Button, RichText, Ui};
#[derive(serde::Deserialize)]
struct Layout {
    rail: f32,
    padding: f32,
    card: f32,
    gap: f32,
    tabs: [String; 3],
}
static L: std::sync::LazyLock<Layout> = std::sync::LazyLock::new(|| {
    toml::from_str(include_str!("../../../../data/theme/home.toml")).unwrap()
});
fn columns(w: f32) -> usize {
    (((w + L.gap) / (L.card + L.gap)) as usize).max(1)
}
impl Picker {
    pub(super) fn landing(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        egui::SidePanel::left("projects_rail")
            .resizable(false)
            .exact_width(
                L.rail.min(
                    ctx.screen_rect().width() * crate::config::panel_metrics().home_rail_fraction,
                ),
            )
            .show(ctx, |ui| {
                ui.add_space(L.padding);
                ui.heading(sentez_types::text::get("studio_home.sentez"));
                ui.weak(sentez_types::text::get("studio_home.engine_studio"));
                ui.add_space(L.padding);
                for (i, label) in L.tabs.iter().enumerate() {
                    if ui
                        .add_sized(
                            [ui.available_width(), L.padding],
                            Button::new(RichText::new(label).strong()).selected(self.page == i),
                        )
                        .clicked()
                    {
                        self.page = i;
                        self.error.clear();
                    }
                    ui.add_space(L.gap / 2.);
                }
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(L.padding))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.heading(
                        [
                            sentez_types::text::get("studio_home.choose_a_template"),
                            sentez_types::text::get("studio_home.open_a_project"),
                            sentez_types::text::get("studio_home.recent_projects"),
                        ][self.page],
                    );
                    ui.add_space(L.padding);
                    if self.page != 0 && !self.error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, &self.error);
                    }
                    match self.page {
                        0 => self.body(ui, s),
                        1 => {
                            for (i, label) in [
                                sentez_types::text::get("studio_home.open_project_folder"),
                                sentez_types::text::get("studio_home.open_snplace"),
                            ]
                            .iter()
                            .enumerate()
                            {
                                if ui.button(*label).clicked() {
                                    let dialog = rfd::FileDialog::new();
                                    let choice = if i == 0 {
                                        dialog.pick_folder()
                                    } else {
                                        dialog.add_filter("Place", &["snplace"]).pick_file()
                                    };
                                    if let Some(p) = choice {
                                        self.load(s, p);
                                        break;
                                    }
                                }
                            }
                        }
                        _ => {
                            let recent = self.history.get_or_insert_with(|| {
                                history_file()
                                    .map(|f| folder::recent(&f))
                                    .unwrap_or_default()
                            });
                            if recent.is_empty() {
                                ui.weak(sentez_types::text::get(
                                    "studio_home.no_recent_projects_create",
                                ));
                            }
                            for p in recent.iter() {
                                if ui.link(p.display().to_string()).clicked() {
                                    let p = p.clone();
                                    self.load(s, p);
                                    break;
                                }
                            }
                        }
                    }
                });
            });
    }
    pub(super) fn cards(&mut self, ui: &mut Ui, templates: &[sentez_project::templates::Template]) {
        macro_rules! thumb {
            ($f:literal) => {
                include_bytes!(concat!("../../../../data/templates/", $f, ".png")).as_slice()
            };
        }
        if self.previews.is_empty() {
            for (t, b) in templates.iter().zip([
                thumb!("baseplate"),
                thumb!("classic_baseplate"),
                thumb!("flat_terrain"),
                thumb!("empty"),
            ]) {
                let im = image::load_from_memory(b).unwrap().into_rgba8();
                self.previews.push(ui.ctx().load_texture(
                    &t.name,
                    egui::ColorImage::from_rgba_unmultiplied(
                        [im.width() as usize, im.height() as usize],
                        &im,
                    ),
                    Default::default(),
                ));
            }
        }
        let width = ui.available_width();
        let n = columns(width);
        let w = ((width + L.gap) / n as f32 - L.gap)
            .min(L.card * crate::config::panel_metrics().home_card_max_scale);
        egui::Grid::new("templates")
            .spacing([L.gap, L.gap])
            .show(ui, |ui| {
                for (i, (t, tex)) in templates.iter().zip(&self.previews).enumerate() {
                    let (r, response) = ui.allocate_exact_size(
                        egui::vec2(
                            w,
                            w * crate::config::panel_metrics().home_image_height_ratio + L.padding,
                        ),
                        egui::Sense::click(),
                    );
                    if response.clicked() {
                        self.template = i;
                    }
                    let v = ui
                        .style()
                        .interact_selectable(&response, self.template == i);
                    let p = ui.painter();
                    p.rect_filled(
                        r,
                        crate::config::panel_metrics().home_card_radius,
                        v.weak_bg_fill,
                    );
                    let image = egui::Rect::from_min_size(
                        r.min,
                        egui::vec2(
                            w,
                            w * crate::config::panel_metrics().home_image_height_ratio,
                        ),
                    );
                    egui::Image::new(tex)
                        .rounding(crate::config::panel_metrics().home_image_radius)
                        .paint_at(ui, image.shrink(2.));
                    p.text(
                        r.center_bottom() - egui::vec2(0., L.padding / 2.),
                        egui::Align2::CENTER_CENTER,
                        &t.name,
                        egui::TextStyle::Button.resolve(ui.style()),
                        v.text_color(),
                    );
                    if self.template == i {
                        p.rect_stroke(
                            r,
                            crate::config::panel_metrics().home_card_radius,
                            ui.visuals().selection.stroke,
                        );
                    }
                    response.on_hover_text(&t.description);
                    if (i + 1) % n == 0 {
                        ui.end_row();
                    }
                }
            });
    }
}
#[test]
fn responsive_columns() {
    assert_eq!(columns(10.), 1);
    assert_eq!(columns(600.), 2);
    assert!(columns(1100.) >= 4);
}

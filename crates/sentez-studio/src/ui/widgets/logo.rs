use egui::{Color32, ColorImage, TextureHandle, TextureOptions, Ui, Vec2};
use sentez_project::brand;

/// The Sentez mark, in the variant that reads on the current panel colour.
pub fn logo(ui: &mut Ui, height: f32) {
    let dark = ui.visuals().dark_mode;
    let id = egui::Id::new(("sentez-logo", dark));
    let texture = ui
        .ctx()
        .data(|d| d.get_temp::<TextureHandle>(id))
        .or_else(|| {
            let pixels = brand::logo(dark)?;
            let size = [pixels.width as usize, pixels.height as usize];
            let image = ColorImage::from_rgba_unmultiplied(size, &pixels.rgba);
            let texture = ui
                .ctx()
                .load_texture("sentez-logo", image, TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(id, texture.clone()));
            Some(texture)
        });
    if let Some(texture) = texture {
        let size = Vec2::splat(height);
        ui.add(
            egui::Image::new((texture.id(), size))
                .tint(Color32::WHITE)
                .fit_to_exact_size(size),
        );
    }
}

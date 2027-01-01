//! Material thumbnails are generated once from the renderer's bundled albedo maps.
use crate::{config, session::EditorSession, ui::rgb};
use egui::{ColorImage, TextureHandle};
use sentez_types::{names as n, EnumValue, InstanceId, Variant};
use std::{
    collections::HashMap,
    sync::mpsc::{self, Receiver},
};

#[derive(Default)]
pub(crate) struct Browser {
    targets: Vec<InstanceId>,
    selection: Vec<InstanceId>,
    epoch: u64,
    filter: String,
    images: HashMap<String, TextureHandle>,
    worker: Option<Receiver<(String, ColorImage)>>,
}

fn preview(bytes: &[u8], side: u32) -> Option<ColorImage> {
    let image = image::load_from_memory(bytes)
        .ok()?
        .thumbnail(side, side)
        .into_rgb8();
    Some(ColorImage::from_rgb(
        [image.width() as usize, image.height() as usize],
        image.as_raw(),
    ))
}

impl Browser {
    pub fn open(&mut self, s: &EditorSession, ids: Vec<InstanceId>) {
        self.targets = ids;
        self.selection.clone_from(&s.selection);
        self.epoch = s.documents.epoch;
        self.filter.clear();
    }

    pub fn close(&mut self) {
        self.targets.clear();
        self.selection.clear();
    }

    fn load(&mut self, ctx: &egui::Context) {
        let m = config::widget_metrics();
        let rx = self.worker.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            let _ = std::thread::Builder::new().spawn(move || {
                for &(_, name, bytes) in sentez_render::BUILTINS {
                    let Some(material) = name.strip_suffix(m.material_suffix.as_str()) else {
                        continue;
                    };
                    if let Some(image) = preview(bytes, m.material_thumbnail) {
                        if tx.send((material.to_string(), image)).is_err() {
                            break;
                        }
                        ctx.request_repaint();
                    }
                }
            });
            rx
        });
        while let Ok((name, image)) = rx.try_recv() {
            self.images.insert(
                name.clone(),
                ctx.load_texture(name, image, egui::TextureOptions::LINEAR),
            );
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, s: &mut EditorSession) {
        if self.targets.is_empty() {
            return;
        }
        if self.epoch != s.documents.epoch
            || self.selection != s.selection
            || s.is_playing()
            || ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
        {
            self.close();
            return;
        }
        self.load(ctx);
        let mut open = true;
        let mut chosen = None;
        let t = &config::ui_text().materials;
        let m = config::widget_metrics();
        let theme = &config::theme().colors;
        let table = sentez_render::gpu::material_table::table();
        egui::Window::new(&t.title)
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .default_width(m.material_width)
            .show(ctx, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.filter)
                        .desired_width(f32::INFINITY)
                        .hint_text(&t.search),
                );
                let dm = s.dm.borrow();
                let Some(info) = dm.db().enum_info(n::Material) else {
                    return;
                };
                let current = match dm.property(self.targets[0], n::Material) {
                    Some(Variant::Enum(e)) => Some(e.value),
                    _ => None,
                };
                let query = self.filter.trim().to_lowercase();
                let items: Vec<_> = info
                    .items
                    .iter()
                    .filter(|i| i.name.to_lowercase().contains(&query))
                    .collect();
                if items.is_empty() {
                    ui.weak(&t.empty);
                }
                egui::ScrollArea::vertical()
                    .max_height(m.material_height)
                    .show(ui, |ui| {
                        let gap = ui.spacing().item_spacing.x;
                        let width = (ui.available_width() + gap) / m.material_columns as f32 - gap;
                        for row in items.chunks(m.material_columns) {
                            ui.horizontal_top(|ui| {
                                for item in row {
                                    ui.vertical(|ui| {
                                        ui.set_width(width);
                                        let (rect, response) = ui.allocate_exact_size(
                                            egui::vec2(width, m.material_tile),
                                            egui::Sense::click(),
                                        );
                                        let entry = table.entry(table.index_of(&item.name));
                                        let fill = m
                                            .material_swatches
                                            .get(&item.name)
                                            .copied()
                                            .unwrap_or(theme.panel_alt);
                                        ui.painter().rect_filled(rect, m.icon_radius, rgb(fill));
                                        if let Some(image) = self
                                            .images
                                            .get(&item.name)
                                            .or_else(|| self.images.get(&entry.name))
                                        {
                                            ui.painter().image(
                                                image.id(),
                                                rect,
                                                egui::Rect::from_min_max(
                                                    egui::Pos2::ZERO,
                                                    egui::pos2(1., 1.),
                                                ),
                                                egui::Color32::WHITE,
                                            );
                                        }
                                        let active = current == Some(item.value);
                                        if active || response.hovered() {
                                            ui.painter().rect_stroke(
                                                rect,
                                                m.icon_radius,
                                                egui::Stroke::new(
                                                    2_f32,
                                                    rgb(if active {
                                                        theme.accent
                                                    } else {
                                                        theme.text_dim
                                                    }),
                                                ),
                                            );
                                        }
                                        let label = ui.add_sized(
                                            [width, ui.spacing().interact_size.y],
                                            egui::Label::new(&item.name)
                                                .truncate()
                                                .sense(egui::Sense::click()),
                                        );
                                        if response.union(label).on_hover_text(&item.name).clicked()
                                        {
                                            chosen = Some(item.value);
                                        }
                                    });
                                }
                            });
                        }
                    });
            });
        if let Some(value) = chosen {
            let changes = self
                .targets
                .iter()
                .map(|id| (*id, Variant::Enum(EnumValue::new(n::Material, value))))
                .collect();
            if let Err(error) = s.edit(&t.title, None, |dm| {
                dm.set_property_batch(n::Material, changes)
            }) {
                s.error(error.to_string());
            }
            open = false;
        }
        if !open {
            self.close();
        }
    }
}

#[test]
fn thumbnail_uses_color_channels_only() {
    let m = config::widget_metrics();
    let (_, _, bytes) = sentez_render::BUILTINS
        .iter()
        .find(|(_, name, _)| name.ends_with(m.material_suffix.as_str()))
        .unwrap();
    let image = preview(bytes, m.material_thumbnail).unwrap();
    assert!(image.width() <= m.material_thumbnail as usize);
    assert!(image.pixels.iter().all(|c| c.a() == u8::MAX));
}

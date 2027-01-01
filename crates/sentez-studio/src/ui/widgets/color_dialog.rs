//! Shared sRGB picker with a session palette and a reversible preview.
use crate::config;
use egui::{ecolor::Hsva, Color32, Context, Rect, Sense, Stroke, Ui, Vec2};
use sentez_types::Color3;

pub struct Picker {
    hsv: Hsva,
    hex: String,
    original: Color3,
    sampling: bool,
}

pub enum Result {
    Preview(Color3),
    Accept,
    Cancel,
}

fn parse_hex(text: &str) -> Option<Color3> {
    let raw = text.trim().trim_start_matches('#');
    if raw.len() != Color3::default().to_hex().len() || !raw.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return None;
    }
    let color = Color32::from_hex(&format!("#{raw}")).ok()?;
    Some(Color3::from_rgb(color.r(), color.g(), color.b()))
}

fn paint(c: Color3) -> Color32 {
    let [r, g, b] = c.to_rgb8();
    Color32::from_rgb(r, g, b)
}

fn basic() -> &'static [Color3] {
    static BASIC: std::sync::LazyLock<Vec<Color3>> = std::sync::LazyLock::new(|| {
        let steps = &config::widget_metrics().picker_basic_steps;
        let mut colors = Vec::new();
        let ramp = |n: u8| (0..n).map(move |v| f32::from(v) / f32::from(n - 1));
        for g in ramp(steps[1]) {
            for r in ramp(steps[0]) {
                for b in ramp(steps[2]) {
                    colors.push(Color3::new(r, g, b));
                }
            }
        }
        colors
    });
    &BASIC
}

fn tiles(ui: &mut Ui, colors: &[Color3], selected: Color3) -> Option<Color3> {
    let m = config::widget_metrics();
    let mut choice = None;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(2.);
        for row in colors.chunks(m.picker_tile_columns) {
            ui.horizontal(|ui| {
                for &c in row {
                    let (rect, response) =
                        ui.allocate_exact_size(m.picker_chip.into(), Sense::click());
                    ui.painter().rect_filled(rect, 1., paint(c));
                    let stroke = if response.hovered() || selected.to_rgb8() == c.to_rgb8() {
                        ui.visuals().selection.stroke
                    } else {
                        ui.visuals().widgets.noninteractive.bg_stroke
                    };
                    ui.painter().rect_stroke(rect, 1., stroke);
                    if response.clicked() {
                        choice = Some(c);
                    }
                }
            });
        }
    });
    choice
}

impl Picker {
    pub fn new(c: Color3) -> Self {
        Self {
            hsv: Hsva::from_rgb([c.r, c.g, c.b]),
            hex: c.to_hex(),
            original: c,
            sampling: false,
        }
    }

    fn color(&self) -> Color3 {
        let [r, g, b] = self.hsv.to_rgb();
        Color3::new(r, g, b)
    }

    fn set(&mut self, c: Color3) {
        self.hsv = Hsva::from_rgb([c.r, c.g, c.b]);
        self.hex = c.to_hex();
    }

    fn spectrum(&mut self, ui: &mut Ui) {
        let m = config::widget_metrics();
        let size = Vec2::from(m.picker_field);
        let (field, drag) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let texture = ui
            .ctx()
            .data_mut(|data| data.get_temp::<egui::TextureHandle>(egui::Id::new("hue_sat")))
            .unwrap_or_else(|| {
                let mut image =
                    egui::ColorImage::new([size.x as usize, size.y as usize], Color32::BLACK);
                for y in 0..image.height() {
                    for x in 0..image.width() {
                        image[(x, y)] = paint(Color3::from_hsv(
                            1. - x as f32 / (size.x - 1.),
                            1. - y as f32 / (size.y - 1.),
                            m.picker_value,
                        ));
                    }
                }
                let texture = ui
                    .ctx()
                    .load_texture("hue_sat", image, egui::TextureOptions::LINEAR);
                ui.ctx()
                    .data_mut(|d| d.insert_temp(egui::Id::new("hue_sat"), texture.clone()));
                texture
            });
        ui.painter().image(
            texture.id(),
            field,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1., 1.)),
            Color32::WHITE,
        );
        if let Some(p) = drag.interact_pointer_pos() {
            self.hsv.h = ((field.right() - p.x) / field.width()).clamp(0., 1.);
            self.hsv.s = ((field.bottom() - p.y) / field.height()).clamp(0., 1.);
        }
        let mark = field.lerp_inside(egui::vec2(1. - self.hsv.h, 1. - self.hsv.s));
        ui.painter().circle_stroke(
            mark,
            m.color_side / 2.,
            Stroke::new(2.0_f32, Color32::WHITE),
        );
        ui.painter().circle_stroke(
            mark,
            m.color_side / 2. - 1.,
            Stroke::new(1.0_f32, Color32::BLACK),
        );
        let (strip, drag) =
            ui.allocate_exact_size(egui::vec2(m.color_side, size.y), Sense::click_and_drag());
        let mut mesh = egui::Mesh::default();
        let top = paint(Color3::from_hsv(self.hsv.h, self.hsv.s, 1.));
        for pos in [
            strip.left_top(),
            strip.right_top(),
            strip.left_bottom(),
            strip.right_bottom(),
        ] {
            mesh.colored_vertex(
                pos,
                if pos.y == strip.top() {
                    top
                } else {
                    Color32::BLACK
                },
            );
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(2, 1, mesh.vertices.len() as u32 - 1);
        ui.painter().add(mesh);
        if let Some(p) = drag.interact_pointer_pos() {
            self.hsv.v = ((strip.bottom() - p.y) / strip.height()).clamp(0., 1.);
        }
        let at = strip.bottom() - strip.height() * self.hsv.v;
        ui.painter()
            .hline(strip.x_range(), at, Stroke::new(2.0_f32, Color32::WHITE));
    }

    fn fields(&mut self, ui: &mut Ui) {
        let labels = &config::ui_text().color_picker;
        let max_hue = f32::from(config::widget_metrics().picker_hue_max);
        let byte = f32::from(u8::MAX);
        let mut values = [self.hsv.h * max_hue, self.hsv.s * byte, self.hsv.v * byte];
        let mut rgb = self.color().to_rgb8();
        let mut changed = false;
        let mut rgb_changed = false;
        egui::Grid::new("color_channels").show(ui, |ui| {
            for (i, (value, channel)) in values.iter_mut().zip(rgb.iter_mut()).enumerate() {
                ui.label(&labels.hsv[i]);
                changed |= ui
                    .add(
                        egui::DragValue::new(value)
                            .range(0.0..=if i == 0 { max_hue } else { byte })
                            .max_decimals(0),
                    )
                    .changed();
                ui.label(&labels.rgb[i]);
                rgb_changed |= ui.add(egui::DragValue::new(channel)).changed();
                ui.end_row();
            }
        });
        if changed {
            self.hsv = Hsva::new(values[0] / max_hue, values[1] / byte, values[2] / byte, 1.);
        }
        if rgb_changed {
            self.set(Color3::from_rgb(rgb[0], rgb[1], rgb[2]));
        }
    }

    pub fn show(&mut self, ctx: &Context, custom: &mut Vec<Color3>) -> Option<Result> {
        let labels = &config::ui_text().color_picker;
        let m = config::widget_metrics();
        let before = self.color();
        let escape = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
        let mut open = true;
        let mut ok = false;
        let mut cancel = false;
        let mut typed = false;
        let screen = ctx.screen_rect();
        let blocker = egui::Area::new(egui::Id::new("color_backdrop"))
            .order(egui::Order::Middle)
            .fixed_pos(screen.min)
            .show(ctx, |ui| ui.allocate_rect(screen, Sense::click_and_drag()))
            .inner;
        if self.sampling {
            if escape {
                self.sampling = false;
                return None;
            }
            ctx.set_cursor_icon(egui::CursorIcon::Crosshair);
            if let Some(p) = blocker.interact_pointer_pos().filter(|_| blocker.clicked()) {
                ctx.data_mut(|d| d.insert_temp(blocker.id, p));
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot);
            }
            let shot = ctx.input(|i| {
                i.events.iter().find_map(|e| match e {
                    egui::Event::Screenshot { image, .. } => Some(image.clone()),
                    _ => None,
                })
            });
            if let Some(image) = shot {
                if let Some(p) = ctx.data_mut(|d| d.remove_temp::<egui::Pos2>(blocker.id)) {
                    let uv = (p - screen.min) / screen.size();
                    let x = (uv.x * image.width() as f32) as usize;
                    let y = (uv.y * image.height() as f32) as usize;
                    if x < image.width() && y < image.height() {
                        let c = image[(x, y)];
                        self.set(Color3::from_rgb(c.r(), c.g(), c.b()));
                        self.sampling = false;
                        return Some(Result::Preview(self.color()));
                    }
                }
            }
            return None;
        }
        egui::Window::new(&labels.title)
            .open(&mut open)
            .order(egui::Order::Foreground)
            .resizable(false)
            .collapsible(false)
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.label(&labels.basic);
                        if let Some(c) = tiles(ui, basic(), before) {
                            self.set(c);
                        }
                        if ui.button(&labels.sample).clicked() {
                            self.sampling = true;
                        }
                        ui.label(&labels.custom);
                        if let Some(c) = tiles(ui, custom, before) {
                            self.set(c);
                        }
                        if ui.button(&labels.add).clicked() {
                            custom.insert(0, self.color());
                            custom.truncate(m.picker_custom_slots);
                        }
                        ui.horizontal(|ui| {
                            for color in [self.original, self.color()] {
                                let (rect, _) = ui.allocate_exact_size(
                                    Vec2::from(m.picker_chip) * 2.,
                                    Sense::hover(),
                                );
                                ui.painter().rect_filled(rect, 1., paint(color));
                            }
                        });
                    });
                    ui.vertical(|ui| {
                        ui.horizontal(|ui| self.spectrum(ui));
                        self.fields(ui);
                        ui.horizontal(|ui| {
                            ui.label(&labels.hex);
                            typed = ui
                                .add(
                                    egui::TextEdit::singleline(&mut self.hex)
                                        .desired_width(m.picker_field[0] / 2.),
                                )
                                .changed();
                            if typed {
                                if let Some(c) = parse_hex(&self.hex) {
                                    self.set(c);
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ok = ui
                                .add_enabled(
                                    parse_hex(&self.hex).is_some(),
                                    egui::Button::new(&labels.ok),
                                )
                                .clicked();
                            cancel = ui.button(&labels.cancel).clicked();
                        });
                    });
                });
            });
        let next = self.color();
        if !open || cancel || escape {
            return Some(Result::Cancel);
        }
        if ok {
            return Some(Result::Accept);
        }
        if next != before {
            if !typed {
                self.hex = next.to_hex();
            }
            return Some(Result::Preview(next));
        }
        None
    }
}

#[test]
fn hex_and_hsv_preserve_byte_colors() {
    let c = parse_hex("#15AaF0").unwrap();
    assert_eq!(Picker::new(c).color().to_rgb8(), c.to_rgb8());
    assert!(parse_hex("888").is_none());
    assert!(parse_hex("nothex").is_none());
}

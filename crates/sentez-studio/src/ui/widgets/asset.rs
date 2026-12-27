//! Shared controls for the asset catalog and local resource pickers.
use crate::config;
use crate::ui::{icons, rgb};
use egui::{pos2, vec2, Color32, FontId, Rect, Response, Sense, Ui, Vec2};

pub(crate) fn tool(ui: &mut Ui, icon: &str, label: &str, side: f32, active: bool) -> Response {
    let c = &config::theme().colors;
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
    let m = config::widget_metrics();
    if active || response.hovered() {
        let fill = if active { c.select_bg } else { c.hover_bg };
        ui.painter().rect_filled(rect, m.icon_radius, rgb(fill));
    }
    let ink = if !ui.is_enabled() {
        rgb(c.text_dim).gamma_multiply(m.disabled_opacity)
    } else if active || response.hovered() {
        rgb(c.text)
    } else {
        rgb(c.text_dim)
    };
    icons::paint(ui.painter(), rect.shrink(m.icon_padding / 2.0), icon, ink);
    response.on_hover_text(label)
}

fn line(ui: &Ui, rect: Rect, text: &str, size: f32, ink: Color32) {
    if rect.width() <= 0.0 {
        return;
    }
    let mut job =
        egui::text::LayoutJob::simple_singleline(text.into(), FontId::proportional(size), ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width());
    let galley = ui.painter().layout_job(job);
    let at = pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter_at(rect).galley(at, galley, ink);
}

pub(crate) struct Entry<'a> {
    pub title: &'a str,
    pub icon: &'a str,
    pub tint: Color32,
    pub selected: bool,
    pub font: f32,
    pub small: f32,
    pub badge: f32,
}

impl Entry<'_> {
    fn surface(&self, ui: &mut Ui, size: Vec2, grid: bool) -> (Rect, Response) {
        let c = &config::theme().colors;
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let radius = config::panel_metrics().asset_radius;
        let fill = if self.selected {
            c.select_bg
        } else if response.hovered() {
            c.hover_bg
        } else if grid {
            c.panel_dark
        } else {
            c.panel
        };
        ui.painter().rect_filled(rect, radius, rgb(fill));
        if self.selected && grid {
            ui.painter().rect_stroke(
                rect,
                radius,
                (config::theme().metrics.frame_line, rgb(c.accent)),
            );
        }
        (rect, response)
    }

    pub fn folder(&self, ui: &mut Ui, height: f32, count: usize) -> Response {
        let c = &config::theme().colors;
        let size = vec2(ui.available_width(), height);
        let (r, response) = self.surface(ui, size, false);
        let pad = config::panel_metrics().asset_label_padding;
        let icon = Rect::from_center_size(
            pos2(r.left() + pad + self.badge / 2.0, r.center().y),
            Vec2::splat(self.badge),
        );
        icons::paint(ui.painter(), icon, self.icon, self.tint);
        let end = ui.painter().text(
            r.right_center() - vec2(pad, 0.0),
            egui::Align2::RIGHT_CENTER,
            count,
            FontId::proportional(self.small),
            rgb(c.text_dim),
        );
        let label = Rect::from_x_y_ranges(icon.right() + pad..=end.left() - pad, r.y_range());
        line(ui, label, self.title, self.font, rgb(c.text));
        response.on_hover_text(self.title)
    }

    pub fn tile(
        &self,
        ui: &mut Ui,
        size: Vec2,
        texture: Option<&egui::TextureHandle>,
        subtitle: &str,
        folder: &str,
        rows: bool,
    ) -> Response {
        let m = config::panel_metrics();
        let c = &config::theme().colors;
        let (r, response) = self.surface(ui, size, !rows);
        let edge = if rows {
            size.y
        } else {
            size.y - m.asset_caption_height
        };
        let area = Rect::from_min_size(r.min, vec2(if rows { edge } else { size.x }, edge))
            .shrink(m.thumbnail_inset);
        let painter = ui.painter_at(r);
        painter.rect_filled(area, m.thumbnail_inset, rgb(c.bg));
        if let Some(t) = texture {
            crate::ui::retain_texture(ui.ctx(), t);
            let scale = (area.size() / t.size_vec2()).min_elem();
            egui::Image::new(t).paint_at(
                ui,
                Rect::from_center_size(area.center(), t.size_vec2() * scale),
            );
        } else {
            icons::paint(
                &painter,
                area.shrink((area.height().min(area.width()) - self.badge).max(0.0) / 2.0),
                self.icon,
                self.tint,
            );
        }
        let pad = m.asset_label_padding;
        if rows {
            let mut col = r.shrink2(vec2(pad, 0.0));
            col.min.x += edge;
            let mut name = col;
            name.max.x = r.center().x;
            line(ui, name, self.title, self.font, rgb(c.text));
            col.min.x = name.right();
            let end = col.max.x;
            col.max.x = col.center().x;
            line(ui, col, subtitle, self.small, self.tint);
            col.min.x = col.max.x;
            col.max.x = end;
            line(ui, col, folder, self.small, rgb(c.text_dim));
        } else {
            let badge = Rect::from_min_size(
                area.left_bottom() + vec2(m.thumbnail_inset, -self.badge - m.thumbnail_inset),
                Vec2::splat(self.badge),
            );
            painter.rect_filled(badge, m.thumbnail_inset, rgb(c.menu_bar));
            icons::paint(
                &painter,
                badge.shrink(m.thumbnail_inset / 2.0),
                self.icon,
                self.tint,
            );
            let mut caption = r.shrink2(vec2(pad, 0.0));
            caption.min.y += edge;
            let middle = caption.center().y;
            let mut title = caption;
            title.max.y = middle;
            line(ui, title, self.title, self.font, rgb(c.text));
            caption.min.y = middle;
            caption.max.y = middle + m.caption_baseline * 2.0;
            line(ui, caption, subtitle, self.small, rgb(c.text_dim));
        }
        response
    }
}

//! One set of viewport rectangles for painting and pointer capture.
use super::*;
use egui::{vec2, Align2, Color32, FontId, Painter, Pos2, Rect};
use sentez_luau::PromptView;

#[derive(Clone, Copy, Deserialize)]
struct Rgba(u8, u8, u8, u8);

#[derive(Deserialize)]
struct Style {
    width: f32,
    height: f32,
    gap: f32,
    radius: f32,
    key_width: f32,
    key_height: f32,
    title_size: f32,
    caption_size: f32,
    line_gap: f32,
    progress_height: f32,
    cursor_size: f32,
    panel: Rgba,
    key: Rgba,
    text: Rgba,
    muted: Rgba,
    accent: Rgba,
}

static STYLE: LazyLock<Style> = LazyLock::new(|| {
    toml::from_str(include_str!(
        "../../../../../data/config/player/prompts.toml"
    ))
    .expect("prompt style")
});

fn color(Rgba(r, g, b, a): Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub(super) struct Panel {
    view: PromptView,
    bounds: Rect,
    clickable: bool,
    title: String,
    caption: String,
}

pub(super) fn panels(rt: &LuauRuntime, rect: Rect) -> Vec<Panel> {
    let style = &*STYLE;
    let dm = rt.data_model().borrow();
    let mut panels: Vec<Panel> = Vec::new();
    let size = vec2(style.width, style.height).min(rect.size());
    for view in rt.visible_prompts().into_iter().filter(|v| !v.custom) {
        let center = rect.min + vec2(view.point.x, view.point.y);
        let origin = (center - size / 2.).clamp(rect.min, rect.max - size);
        let mut bounds = Rect::from_min_size(origin, size);
        for other in &panels {
            if bounds.intersects(other.bounds) {
                let down = other.bounds.bottom() + style.gap;
                let top = if down + size.y <= rect.bottom() {
                    down
                } else {
                    other.bounds.top() - size.y - style.gap
                };
                bounds = Rect::from_min_size(egui::pos2(origin.x, top), size);
            }
        }
        let text = |name| {
            dm.property(view.id, name)
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_default()
        };
        panels.push(Panel {
            title: text(names::ActionText),
            caption: text(names::ObjectText),
            clickable: dm
                .property(view.id, names::ClickablePrompt)
                .and_then(|v| v.as_bool())
                .unwrap_or_default(),
            view,
            bounds,
        });
    }
    panels
}

pub(super) fn hit(panels: &[Panel], at: Pos2) -> Option<InstanceId> {
    panels
        .iter()
        .rev()
        .find(|p| p.clickable && p.bounds.contains(at))
        .map(|p| p.view.id)
}

impl Screen {
    /// Paint over the scene and PlayerGui in both Studio and Player.
    pub fn paint_interactions(&self, painter: &Painter) {
        let s = &*STYLE;
        for panel in &self.prompts {
            let bounds = panel.bounds;
            let paint = painter.with_clip_rect(bounds.intersect(painter.clip_rect()));
            paint.rect_filled(bounds, s.radius, color(s.panel));
            let key = Rect::from_center_size(
                egui::pos2(bounds.left() + s.gap + s.key_width / 2., bounds.center().y),
                vec2(s.key_width, s.key_height),
            );
            paint.rect_filled(key, s.radius, color(s.key));
            let label = panel
                .view
                .label
                .strip_prefix("Button")
                .unwrap_or(&panel.view.label);
            let font = if label.len() > 2 {
                s.caption_size
            } else {
                s.title_size
            };
            paint.with_clip_rect(key.intersect(paint.clip_rect())).text(
                key.center(),
                Align2::CENTER_CENTER,
                label,
                FontId::proportional(font),
                color(s.text),
            );
            let x = key.right() + s.gap;
            let mut y = bounds.center().y;
            if !panel.caption.is_empty() {
                paint.text(
                    egui::pos2(x, y - s.line_gap),
                    Align2::LEFT_CENTER,
                    &panel.caption,
                    FontId::proportional(s.caption_size),
                    color(s.muted),
                );
                y += s.line_gap;
            }
            paint.text(
                egui::pos2(x, y),
                Align2::LEFT_CENTER,
                &panel.title,
                FontId::proportional(s.title_size),
                color(s.text),
            );
            if panel.view.progress > 0. {
                let start = bounds.left_bottom() + vec2(s.gap, -s.progress_height);
                let width = (bounds.width() - s.gap * 2.).max(0.) * panel.view.progress;
                paint.rect_filled(
                    Rect::from_min_size(start, vec2(width, s.progress_height)),
                    s.progress_height,
                    color(s.accent),
                );
            }
        }
        if let Some((at, texture)) = &self.icon {
            painter.image(
                texture.id(),
                Rect::from_min_size(*at, egui::Vec2::splat(s.cursor_size)),
                Rect::from_min_max(Pos2::ZERO, egui::pos2(1., 1.)),
                Color32::WHITE,
            );
        }
    }
}

use super::{cell, CellEvent};
use crate::config::{self, SliderSpec};
use crate::ui::{icons, rgb};
use egui::{pos2, vec2, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

pub fn number_slider(
    ui: &mut Ui,
    id: Id,
    rect: Rect,
    current: f64,
    spec: &SliderSpec,
    mixed: bool,
    enabled: bool,
) -> Option<f64> {
    let theme = config::theme();
    let (m, c) = (&theme.metrics, &theme.colors);
    let [w, h] = m.slider_handle;
    let spin_end = rect.left() + m.number_field.min(rect.width() / 2.0);
    let arrow_x = spin_end - config::widget_metrics().property_arrow_side;
    let ink = rgb(if enabled { c.text } else { c.text_dim });
    let painter = ui.painter().with_clip_rect(rect);
    painter.rect_filled(rect, 0.0, rgb(c.slider_bg));
    let mut edit = None;
    if arrow_x > rect.left() {
        let text_rect = Rect::from_min_max(rect.min, pos2(arrow_x, rect.bottom()));
        let shown = if mixed {
            String::new()
        } else {
            current.to_string()
        };
        if let CellEvent::Commit(input) = cell(ui, id, text_rect, &shown, ink, enabled, false) {
            edit = input
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|v| v.is_finite())
                .map(|v| v.clamp(spec.min, spec.max));
        }
        for (index, icon) in m.slider_arrows.iter().enumerate() {
            let top = if index == 0 {
                rect.top()
            } else {
                rect.center().y
            };
            let button = Rect::from_min_size(
                pos2(arrow_x, top),
                vec2(spin_end - arrow_x, rect.height() / 2.0),
            );
            if enabled {
                let response = ui.interact(button, id.with(index), Sense::click());
                if response.hovered() {
                    painter.rect_filled(button, 0.0, rgb(c.hover_bg));
                }
                if response.clicked() {
                    edit = Some(spec.snap(current, if index == 0 { 1.0 } else { -1.0 }));
                }
            }
            icons::paint(
                &painter,
                Rect::from_center_size(button.center(), Vec2::splat(w)),
                icon,
                ink,
            );
        }
    }
    let rail = Rect::from_min_max(pos2(spin_end + m.slider_gap, rect.top()), rect.max);
    let travel = rail.width() - w;
    if travel > 0.0 {
        let start = rail.left() + w / 2.0;
        let range = spec.max - spec.min;
        if enabled {
            let response = ui.interact(rail, id.with("rail"), Sense::click_and_drag());
            if response.clicked() || response.dragged() || response.drag_stopped() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let t = ((pos.x - start) / travel).clamp(0.0, 1.0);
                    edit = Some(spec.snap(spec.min + f64::from(t) * range, 0.0));
                }
            }
        }
        let y = rail.center().y;
        painter.rect_filled(
            Rect::from_min_max(pos2(start, y), pos2(rail.right(), y + m.slider_gap)),
            0.0,
            rgb(c.divider),
        );
        if !mixed || edit.is_some() {
            let t = ((edit.unwrap_or(current) - spec.min) / range).clamp(0.0, 1.0);
            let handle = Rect::from_center_size(
                pos2(start + travel * t as f32, y + m.frame_line / 2.0),
                vec2(w, h),
            );
            painter.rect_filled(handle, 0.0, rgb(c.divider));
            painter.rect_stroke(
                handle,
                0.0,
                Stroke::new(m.frame_line, rgb(c.panel_dark)),
                StrokeKind::Inside,
            );
        }
    }
    edit.filter(|v| enabled && (mixed || *v != current))
}

#[cfg(test)]
mod tests {
    #[test]
    fn transparency_ticks_round_and_stop_at_bounds() {
        let spec = crate::config::properties_layout()
            .slider(sentez_types::names::Transparency)
            .unwrap();
        assert_eq!(spec.snap(0.537, 0.0), 0.55);
        assert_eq!(spec.snap(0.35, 1.0), 0.4);
        assert_eq!(spec.snap(1.0, 1.0), 1.0);
        assert_eq!(spec.snap(0.0, -1.0), 0.0);
    }

    #[test]
    fn slider_configuration_is_ordered() {
        for slider in &crate::config::properties_layout().slider {
            assert!(slider.min < slider.max, "{}", slider.property);
            assert!(slider.step > 0.0, "{}", slider.property);
        }
    }
}

use super::{rgb, viewport_metrics, Painter, Pos2, Rect, Stroke, Vec2};
use egui::{Color32, FontId, Shape};

pub(super) fn draw(p: &Painter, r: Rect, parent: Rect, moving: bool) {
    let m = &viewport_metrics().ruler;
    let color = rgb(m.line);
    let label = |at: Pos2, text: String, main: bool| {
        let (font, pad, bg, border) = if main {
            (
                m.readout_font,
                m.readout_pad,
                rgb(m.readout_bg),
                rgb(m.readout_border),
            )
        } else {
            let (red, green, blue, alpha) = m.background;
            (
                m.font,
                m.pad,
                Color32::from_rgba_unmultiplied(red, green, blue, alpha),
                color,
            )
        };
        let pad = Vec2::from(pad);
        let galley = p.layout_no_wrap(text, FontId::proportional(font), rgb(m.text));
        let bounds = Rect::from_center_size(at, galley.size() + pad * 2.);
        p.rect_filled(bounds, m.rounding, bg);
        p.rect_stroke(bounds, m.rounding, Stroke::new(m.border, border));
        p.galley(bounds.min + pad, galley, rgb(m.text));
    };
    let c = r.center();
    if moving {
        for (a, b, d) in [
            (
                r.left_center(),
                egui::pos2(parent.left(), c.y),
                r.left() - parent.left(),
            ),
            (
                r.right_center(),
                egui::pos2(parent.right(), c.y),
                parent.right() - r.right(),
            ),
            (
                r.center_top(),
                egui::pos2(c.x, parent.top()),
                r.top() - parent.top(),
            ),
            (
                r.center_bottom(),
                egui::pos2(c.x, parent.bottom()),
                parent.bottom() - r.bottom(),
            ),
        ] {
            if d.abs() < m.minimum {
                continue;
            }
            p.extend(Shape::dashed_line(
                &[a, b],
                Stroke::new(m.width, color),
                m.dash,
                m.gap,
            ));
            label(a + (b - a) / 2., (d.round() as i32).to_string(), false);
        }
    }
    let (v, separator) = if moving {
        (r.min - parent.min, &m.position_separator)
    } else {
        (r.size(), &m.size_separator)
    };
    label(
        r.center_bottom() + egui::vec2(0., m.offset),
        format!("{}{separator}{}", v.x.round() as i32, v.y.round() as i32),
        true,
    );
}

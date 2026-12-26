//! Text painting for `TextLabel`, `TextButton` and `TextBox`.

use super::*;

pub(super) fn text(painter: &Painter, dm: &DataModel, id: InstanceId, bounds: Rect) {
    let Some(value) = dm.property(id, names::Text) else {
        return;
    };
    let Some(value) = value.as_str().filter(|t| !t.is_empty()) else {
        return;
    };
    let size = dm
        .property(id, names::TextSize)
        .and_then(|v| v.as_f64())
        .unwrap_or_default() as f32;
    if size < 1.0 {
        return;
    }
    let wrapped = dm
        .property(id, names::TextWrapped)
        .and_then(|v| v.as_bool())
        .unwrap_or_default();
    let tint = color(dm, id, names::TextColor3, names::TextTransparency);
    let wrap = if wrapped {
        bounds.width()
    } else {
        f32::INFINITY
    };
    let mut job = LayoutJob::simple(value.to_owned(), FontId::proportional(size), tint, wrap);
    job.halign = alignment(dm, id, names::TextXAlignment, "TextXAlignment");
    let x = along(job.halign, bounds.left(), bounds.right());
    let vertical = alignment(dm, id, names::TextYAlignment, "TextYAlignment");
    let galley = painter.ctx().fonts(|f| f.layout_job(job));
    let height = galley.size().y;
    let y = along(vertical, bounds.top(), bounds.bottom() - height);
    painter.galley(egui::pos2(x, y), galley, tint);
}

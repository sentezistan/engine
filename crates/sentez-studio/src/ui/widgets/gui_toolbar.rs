use crate::{
    config::{viewport_metrics, GuiAction},
    ui::{icons, rgb},
};
use egui::{Area, Color32, Frame, Margin, Order, Rect, Sense, Stroke, Ui, Vec2};

pub(crate) fn gui_toolbar(ui: &Ui, viewport: Rect, bounds: Rect) -> Option<usize> {
    let bar = &viewport_metrics().gui_bar;
    let count = bar.buttons.len() as f32;
    let [x, y] = bar.padding;
    let width = (bar.side + bar.gap) * count - bar.gap + 2. * x;
    let height = bar.side + 2. * y;
    let left = viewport.left() + bar.margin;
    let right = viewport.right() - width - bar.margin;
    let below = bounds.bottom() + bar.below;
    let top = if below + height + bar.margin <= viewport.bottom() {
        below
    } else {
        (bounds.top() - bar.above - height).max(viewport.top() + bar.margin)
    };
    let pos = egui::pos2(
        (bounds.center().x - width / 2.)
            .clamp(left, right.max(left))
            .round(),
        top.round(),
    );
    let rgba = |(r, g, b, a)| Color32::from_rgba_unmultiplied(r, g, b, a);
    let mut click = None;
    Area::new(ui.id().with(std::any::TypeId::of::<GuiAction>()))
        .order(Order::Foreground)
        .fixed_pos(pos)
        .movable(false)
        .show(ui.ctx(), |ui| {
            Frame::none()
                .fill(rgba(bar.background))
                .rounding(bar.rounding)
                .stroke(Stroke::new(bar.border_width, rgba(bar.border)))
                .inner_margin(Margin::symmetric(x, y))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = bar.gap;
                        for (index, item) in bar.buttons.iter().enumerate() {
                            let (rect, response) =
                                ui.allocate_exact_size(Vec2::splat(bar.side), Sense::click());
                            let danger = item.action == GuiAction::Delete;
                            if response.hovered() {
                                ui.painter().rect_filled(
                                    rect,
                                    bar.hover_rounding,
                                    rgba(if danger { bar.danger_hover } else { bar.hover }),
                                );
                            }
                            icons::paint(
                                ui.painter(),
                                rect.shrink(bar.inset),
                                &item.icon,
                                rgb(if danger { bar.danger } else { bar.ink }),
                            );
                            if response.on_hover_text(item.tip.as_str()).clicked() {
                                click = Some(index);
                            }
                        }
                    });
                });
        });
    click
}

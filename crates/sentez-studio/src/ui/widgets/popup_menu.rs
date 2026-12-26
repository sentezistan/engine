//! Right-click menus with the reference geometry: content-sized rows, one right-aligned
//! shortcut column and hover-opened submenus beside their parent row.

use crate::config::{self, widget_metrics};
use crate::ui::rgb;
use egui::{Align2, Color32, Context, FontId, Id, Key, Pos2, Rect, Response, Sense, Stroke, Ui};

#[derive(Default)]
pub struct MenuEntry {
    pub key: String,
    pub label: String,
    pub shortcut: String,
    pub enabled: bool,
    pub separator: bool,
    pub items: Vec<MenuEntry>,
}

impl MenuEntry {
    pub fn item(key: impl Into<String>, label: impl Into<String>, enabled: bool) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            enabled,
            ..Self::default()
        }
    }

    pub fn sub(label: impl Into<String>, items: Vec<MenuEntry>) -> Self {
        Self {
            label: label.into(),
            enabled: items.iter().any(|i| i.enabled),
            items,
            ..Self::default()
        }
    }

    pub fn separator() -> Self {
        Self {
            separator: true,
            ..Self::default()
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = shortcut.into();
        self
    }
}

#[derive(Clone)]
struct State {
    owner: Id,
    at: Pos2,
    open: Vec<usize>,
    rects: Vec<Rect>,
    seen: u64,
}

fn state_id() -> Id {
    Id::new("sentez_popup_menu")
}

fn font() -> FontId {
    FontId::proportional(config::theme().metrics.font_size)
}

/// Shows the menu of `response` while it is open and returns the chosen entry's key.
pub fn popup_menu(response: &Response, build: impl FnOnce() -> Vec<MenuEntry>) -> Option<String> {
    let ctx = response.ctx.clone();
    let frame = ctx.cumulative_pass_nr();
    let mut state: Option<State> = ctx.data(|d| d.get_temp(state_id()));
    if response.secondary_clicked() {
        state = ctx.input(|i| i.pointer.interact_pos()).map(|at| State {
            owner: response.id,
            at,
            open: Vec::new(),
            rects: Vec::new(),
            seen: frame,
        });
        ctx.data_mut(|d| match &state {
            Some(s) => d.insert_temp(state_id(), s.clone()),
            None => d.remove::<State>(state_id()),
        });
    }
    let mut state = state.filter(|s| s.owner == response.id)?;
    // A menu whose row stopped being drawn must not come back later.
    let stale = state.seen + 2 < frame;
    let outside = !response.secondary_clicked()
        && ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !state.rects.iter().any(|r| r.contains(p)))
        });
    if stale || outside || ctx.input(|i| i.key_pressed(Key::Escape)) {
        ctx.data_mut(|d| d.remove::<State>(state_id()));
        return None;
    }
    state.seen = frame;
    let entries = build();
    let chosen = show_levels(&ctx, &entries, &mut state);
    ctx.data_mut(|d| {
        if chosen.is_some() {
            d.remove::<State>(state_id());
        } else {
            d.insert_temp(state_id(), state);
        }
    });
    ctx.request_repaint();
    chosen
}

struct Columns {
    content: f32,
    outer: f32,
}

fn columns(ctx: &Context, entries: &[MenuEntry], min: f32) -> Columns {
    let m = widget_metrics();
    let width = |t: &str| {
        ctx.fonts(|f| {
            f.layout_no_wrap(t.to_owned(), font(), Color32::WHITE)
                .size()
                .x
        })
    };
    let max = |f: &dyn Fn(&MenuEntry) -> f32| entries.iter().map(f).fold(0.0, f32::max);
    let label = max(&|e| width(&e.label));
    let shortcut = max(&|e| width(&e.shortcut));
    let arrow = max(&|e| {
        if e.items.is_empty() {
            0.0
        } else {
            width(&m.popup_arrow)
        }
    });
    let trail = shortcut.max(arrow);
    let trail = if trail > 0.0 {
        m.popup_column_gap + trail
    } else {
        0.0
    };
    let content = min.max(label + trail + 2.0 * m.popup_pad_x).ceil();
    Columns {
        content,
        outer: content + 2.0 * m.popup_margin,
    }
}

fn show_levels(ctx: &Context, root: &[MenuEntry], state: &mut State) -> Option<String> {
    let m = widget_metrics();
    let theme = config::theme();
    let inset = m.popup_margin;
    let screen = ctx.screen_rect();
    let pointer = ctx.input(|i| i.pointer.clone());
    let mut entries = root;
    let mut min_width = m.popup_min_width;
    let mut pos = state.at;
    let mut rects = Vec::new();
    let mut chosen = None;
    let mut level = 0;
    loop {
        let cols = columns(ctx, entries, min_width);
        if level == 0 {
            if pos.x + cols.outer > screen.right() {
                pos.x = (pos.x - cols.outer).max(screen.left());
            }
        } else if let Some(parent) = rects.last().copied() {
            let parent: Rect = parent;
            if pos.x + cols.outer > screen.right() {
                pos.x = parent.left() - m.popup_submenu_gap - cols.outer;
            }
        }
        let open = state.open.get(level).copied();
        let mut rows = Vec::new();
        let area = egui::Area::new(state_id().with(level))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .constrain(true)
            .fade_in(false)
            .show(ctx, |ui| {
                egui::Frame::none()
                    .fill(rgb(theme.colors.panel))
                    .stroke(Stroke::new(
                        theme.metrics.frame_line,
                        rgb(theme.colors.divider),
                    ))
                    .rounding(theme.metrics.window_rounding)
                    .inner_margin(m.popup_margin)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(0.0, m.popup_spacing);
                        ui.set_width(cols.content);
                        for (index, entry) in entries.iter().enumerate() {
                            if entry.separator {
                                separator(ui, cols.content);
                                continue;
                            }
                            let (rect, resp) = row(ui, entry, cols.content, open == Some(index));
                            rows.push((index, rect));
                            if resp.clicked() && entry.enabled && entry.items.is_empty() {
                                chosen = Some(entry.key.clone());
                            }
                        }
                    });
            });
        let outer = area.response.rect;
        rects.push(outer);
        let hover = pointer.hover_pos();
        let expand = egui::vec2(0.0, m.popup_spacing / 2.0);
        let hovered = hover.and_then(|p| {
            rows.iter()
                .find(|(_, r)| r.expand2(expand).contains(p))
                .copied()
        });
        // Keep the submenu while the pointer travels towards it across sibling rows.
        let towards = state.rects.get(level + 1).is_some_and(|sub| {
            !pointer.is_still() && hover.is_some_and(|p| sub.intersects_ray(p, pointer.direction()))
        });
        let inside = hover.is_some_and(|p| outer.shrink(inset).contains(p));
        if inside && !towards && open.is_some() && hovered.map(|h| h.0) != open {
            state.open.truncate(level);
        }
        if state.open.len() <= level && !towards {
            if let Some((index, _)) = hovered {
                if entries[index].enabled && !entries[index].items.is_empty() {
                    state.open.push(index);
                }
            }
        }
        let Some(&index) = state.open.get(level) else {
            break;
        };
        let Some((_, rect)) = rows.iter().find(|r| r.0 == index).copied() else {
            break;
        };
        pos = egui::pos2(outer.right() + m.popup_submenu_gap, rect.top() - inset);
        entries = &entries[index].items;
        min_width = 0.0;
        level += 1;
    }
    state.rects = rects;
    chosen
}

fn separator(ui: &mut Ui, width: f32) {
    let theme = config::theme();
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(width, widget_metrics().popup_separator_height),
        Sense::hover(),
    );
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(theme.metrics.frame_line, rgb(theme.colors.divider)),
    );
}

fn row(ui: &mut Ui, entry: &MenuEntry, width: f32, open: bool) -> (Rect, Response) {
    let m = widget_metrics();
    let c = &config::theme().colors;
    let (rect, resp) =
        ui.allocate_exact_size(egui::vec2(width, m.popup_row_height), Sense::click());
    let painter = ui.painter();
    if entry.enabled {
        if resp.hovered() {
            painter.rect_filled(rect, m.popup_item_radius, rgb(c.hover_bg));
        } else if open {
            painter.rect_filled(rect, m.popup_item_radius, rgb(c.menu_bar));
        }
    }
    let fade = |color: Color32| {
        if entry.enabled {
            color
        } else {
            color.gamma_multiply(m.popup_disabled_opacity)
        }
    };
    painter.text(
        egui::pos2(rect.left() + m.popup_pad_x, rect.center().y),
        Align2::LEFT_CENTER,
        &entry.label,
        font(),
        fade(rgb(c.text)),
    );
    let (trail, color) = if entry.items.is_empty() {
        (entry.shortcut.as_str(), rgb(c.text_dim))
    } else {
        (m.popup_arrow.as_str(), rgb(c.text))
    };
    if !trail.is_empty() {
        painter.text(
            egui::pos2(rect.right() - m.popup_pad_x, rect.center().y),
            Align2::RIGHT_CENTER,
            trail,
            font(),
            fade(color),
        );
    }
    (rect, resp)
}

#[cfg(test)]
mod tests;

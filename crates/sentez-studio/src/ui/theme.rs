use crate::config;
use egui::{Color32, Margin, Rounding, Stroke};

pub fn rgb(c: crate::config::Rgb) -> Color32 {
    Color32::from_rgb(c[0], c[1], c[2])
}

pub fn apply(ctx: &egui::Context) {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    ctx.set_theme(egui::Theme::Dark);
    let mut style = (*ctx.style()).clone();
    let mut v = egui::Visuals::dark();
    v.warn_fg_color = rgb(c.warn);
    v.panel_fill = rgb(c.panel);
    v.window_fill = rgb(c.panel);
    v.extreme_bg_color = rgb(c.panel_dark);
    v.faint_bg_color = rgb(c.faint);
    v.override_text_color = Some(rgb(c.text));
    v.selection.bg_fill = rgb(c.select_bg);
    v.selection.stroke = Stroke::new(1.0_f32, rgb(c.select));
    v.hyperlink_color = rgb(c.accent);
    v.window_rounding = Rounding::same(m.window_rounding);
    v.menu_rounding = Rounding::same(m.window_rounding);
    v.popup_shadow = egui::epaint::Shadow::NONE;

    v.window_stroke = Stroke::new(m.frame_line, rgb(c.divider));
    for (w, fill, border, ink) in [
        (
            &mut v.widgets.noninteractive,
            c.panel_dark,
            Some(c.divider),
            c.text,
        ),
        (&mut v.widgets.inactive, c.panel_alt, None, c.text),
        (&mut v.widgets.hovered, c.hover_bg, Some(c.divider), c.text),
        (
            &mut v.widgets.active,
            c.select_bg,
            Some(c.select),
            c.selection_text,
        ),
        (&mut v.widgets.open, c.menu_bar, Some(c.divider), c.text),
    ] {
        w.bg_fill = rgb(fill);
        w.weak_bg_fill = rgb(fill);
        w.fg_stroke = Stroke::new(m.frame_line, rgb(ink));
        if let Some(color) = border {
            w.bg_stroke = Stroke::new(m.frame_line, rgb(color));
        }
        w.rounding = Rounding::same(m.rounding);
    }
    style.visuals = v;
    style.spacing.item_spacing = egui::vec2(m.item_spacing[0], m.item_spacing[1]);
    style.spacing.button_padding = egui::vec2(m.button_padding[0], m.button_padding[1]);
    style.spacing.indent = m.indent;
    style.spacing.scroll = egui::style::ScrollStyle::solid();
    style.animation_time = m.animation_time;
    for (style_kind, size) in [
        (egui::TextStyle::Body, m.font_size),
        (egui::TextStyle::Button, m.font_size),
        (egui::TextStyle::Small, m.small_font_size),
        (egui::TextStyle::Monospace, m.code_font_size),
    ] {
        if let Some(f) = style.text_styles.get_mut(&style_kind) {
            f.size = size;
        }
    }
    ctx.set_style(style);
}

pub fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let t = config::theme();
    let (c, m) = (&t.colors, &t.metrics);
    let mut s = egui_dock::Style::from_egui(style);
    s.tab_bar.bg_fill = rgb(c.panel_dark);
    s.tab_bar.hline_color = rgb(c.divider);
    s.tab_bar.height = m.dock_tab_bar_height;
    s.tab_bar.fill_tab_bar = false;
    s.tab_bar.rounding = Rounding::ZERO;
    let corners = Rounding {
        nw: m.dock_corner,
        ne: m.dock_corner,
        ..Rounding::ZERO
    };
    for tab in [&mut s.tab.active, &mut s.tab.focused] {
        tab.bg_fill = rgb(c.active_tab);
        tab.text_color = rgb(c.text);
        tab.rounding = corners;
        tab.outline_color = rgb(c.divider);
    }
    s.tab.inactive.bg_fill = Color32::TRANSPARENT;
    s.tab.hovered.text_color = rgb(c.text);
    s.tab.inactive.text_color = rgb(c.text_dim);
    s.tab.inactive.outline_color = Color32::TRANSPARENT;
    s.tab.inactive.rounding = corners;
    s.tab.hovered.bg_fill = rgb(c.hover_bg);
    s.tab.hovered.outline_color = Color32::TRANSPARENT;
    s.tab.hovered.rounding = corners;
    s.tab.hline_below_active_tab_name = false;
    s.tab.tab_body.bg_fill = rgb(c.panel);
    s.tab.tab_body.inner_margin = Margin::ZERO;
    s.tab.tab_body.stroke = Stroke::NONE;
    s.buttons.close_tab_color = rgb(c.text_dim);
    s.buttons.close_tab_active_color = rgb(c.text);
    s.buttons.close_tab_bg_fill = Color32::TRANSPARENT;
    s.separator.width = m.dock_separator_width;
    s.separator.color_idle = rgb(c.divider);
    s.separator.color_hovered = rgb(c.accent);
    s.separator.color_dragged = rgb(c.select);
    s.main_surface_border_stroke = Stroke::NONE;
    s.overlay.selection_color = rgb(c.accent).gamma_multiply(m.overlay_tint);
    s.overlay.button_color = rgb(c.panel_alt);
    s.overlay.button_border_stroke = Stroke::new(1.0_f32, rgb(c.accent));
    s.overlay.max_button_size = m.overlay_button;
    s.overlay.surface_fade_opacity = m.overlay_fade;
    s.overlay.overlay_type = egui_dock::OverlayType::Widgets;
    s
}

#[test]
fn widget_states_follow_palette() {
    let ctx = egui::Context::default();
    apply(&ctx);
    let c = &config::theme().colors;
    let w = &ctx.style().visuals.widgets;
    assert_eq!(w.open.bg_fill, rgb(c.menu_bar));
    assert_eq!(w.hovered.bg_stroke.color, rgb(c.divider));
    assert_eq!(w.active.bg_fill, rgb(c.select_bg));
    assert_eq!(w.noninteractive.bg_fill, rgb(c.panel_dark));
}

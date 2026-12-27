use crate::config;
use crate::parenting;
use crate::ui::rgb;
use crate::ui::widgets::class_row;
use egui::{Area, Frame, Id, Order, Pos2, TextEdit};
use sentez_reflection::ClassDb;
use sentez_types::InstanceId;

/// The searchable class list that opens from the Explorer's "+" button.
pub struct InsertPopup {
    pub parent: InstanceId,
    pub pos: Pos2,
    query: String,
    fresh: bool,
    recommended: Vec<String>,
    groups: Vec<(String, Vec<String>)>,
}

pub enum PopupResult {
    Open,
    Close,
    Pick(String),
}

/// Classes containing `query`, prefix matches first.
pub fn filter(groups: &[(String, Vec<String>)], query: &str) -> Vec<(String, Vec<String>)> {
    let q = query.trim().to_lowercase();
    groups
        .iter()
        .filter_map(|(cat, classes)| {
            let mut hits: Vec<String> = classes
                .iter()
                .filter(|c| q.is_empty() || c.to_lowercase().contains(&q))
                .cloned()
                .collect();
            hits.sort_by_key(|c| (!c.to_lowercase().starts_with(&q), c.clone()));
            (!hits.is_empty()).then(|| (cat.clone(), hits))
        })
        .collect()
}

impl InsertPopup {
    pub fn new(db: &ClassDb, parent: InstanceId, parent_class: &str, pos: Pos2) -> Self {
        let groups = parenting::candidates(db, parent_class);
        let rules = &config::panel_metrics().insert_suggestions;
        let mut ranked = Vec::new();
        for (category, classes) in &groups {
            for class in classes {
                let rank = rules
                    .iter()
                    .filter(|(_, items)| items.contains(class))
                    .map(|(base, _)| base.as_str())
                    .chain(
                        config::insertables()
                            .iter()
                            .filter(|item| item.class == *class)
                            .map(|item| item.parent.as_str()),
                    )
                    .filter(|base| db.is_a(parent_class, base))
                    .map(|base| base != parent_class)
                    .min();
                if let Some(inherited) = rank {
                    ranked.push((inherited, category.clone(), class.clone()));
                }
            }
        }
        ranked.sort();
        Self {
            recommended: ranked.into_iter().map(|(_, _, name)| name).collect(),
            parent,
            pos,
            query: String::new(),
            fresh: true,
            groups,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, db: &ClassDb) -> PopupResult {
        let t = config::theme();
        let c = &t.colors;
        let mut result = PopupResult::Open;
        let mut first = None;
        let m = config::panel_metrics();
        let room = (ctx.screen_rect().height() - 2. * m.insert_edge_gap).max(0.);
        let height = (room - m.insert_reserved)
            .clamp(m.insert_min_height, m.insert_list_height)
            .min((room - m.insert_header_height).max(0.));
        let pos = self.fit(ctx, height);
        let area = Area::new(Id::new("explorer_insert_popup"))
            .order(Order::Foreground)
            .fixed_pos(pos)
            .default_size(egui::vec2(
                m.insert_width + 2. * m.insert_margin,
                height + m.insert_header_height,
            ))
            .show(ctx, |ui| {
                Frame::popup(ui.style())
                    .fill(rgb(c.panel))
                    .inner_margin(crate::config::panel_metrics().insert_margin)
                    .show(ui, |ui| {
                        ui.set_width(crate::config::panel_metrics().insert_width);
                        let edit = ui.add(
                            TextEdit::singleline(&mut self.query)
                                .hint_text(sentez_types::text::get("studio_insert_popup.search"))
                                .desired_width(f32::INFINITY),
                        );
                        if self.fresh {
                            edit.request_focus();
                            self.fresh = false;
                        }
                        let mut shown = filter(&self.groups, &self.query);
                        if self.query.trim().is_empty() && !self.recommended.is_empty() {
                            for (_, classes) in &mut shown {
                                classes.retain(|name| !self.recommended.contains(name));
                            }
                            shown.retain(|(_, classes)| !classes.is_empty());
                            shown.insert(
                                0,
                                (m.insert_recommended.clone(), self.recommended.clone()),
                            );
                        }
                        first = shown.first().and_then(|(_, v)| v.first()).cloned();
                        ui.add_space(2.0);
                        egui::ScrollArea::vertical()
                            .min_scrolled_height(height)
                            .max_height(height)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                ui.spacing_mut().item_spacing.y = 0.0;
                                for (category, classes) in &shown {
                                    ui.add_space(crate::config::panel_metrics().insert_gap);
                                    ui.label(
                                        egui::RichText::new(category)
                                            .small()
                                            .color(rgb(c.text_dim)),
                                    );
                                    for class in classes {
                                        let (icon, color) = config::class_icon(db, class);
                                        let resp = class_row(ui, class, icon, color);
                                        if resp.clicked() {
                                            result = PopupResult::Pick(class.clone());
                                        }
                                    }
                                }
                                if shown.is_empty() {
                                    ui.weak(sentez_types::text::get(
                                        "studio_insert_popup.no_matching_classes",
                                    ));
                                }
                            });
                    });
            });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            return PopupResult::Close;
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            if let Some(class) = first {
                return PopupResult::Pick(class);
            }
        }
        let outside = ctx.input(|i| {
            i.pointer.any_pressed()
                && i.pointer
                    .interact_pos()
                    .is_some_and(|p| !area.response.rect.contains(p))
        });
        if outside {
            return PopupResult::Close;
        }
        result
    }

    /// Keeps the popup on screen when the Explorer is near an edge.
    fn fit(&self, ctx: &egui::Context, height: f32) -> Pos2 {
        let m = config::panel_metrics();
        let screen = ctx.screen_rect().shrink(m.insert_edge_gap);
        let max = screen.max
            - egui::vec2(
                m.insert_width + 2. * m.insert_margin,
                height + m.insert_header_height,
            );
        self.pos.max(screen.min).min(max.max(screen.min))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groups() -> Vec<(String, Vec<String>)> {
        vec![
            (
                "Parts".into(),
                vec!["Part".into(), "WedgePart".into(), "TrussPart".into()],
            ),
            ("Scripts".into(), vec!["Script".into()]),
        ]
    }

    #[test]
    fn typing_filters_and_prefix_matches_come_first() {
        let r = filter(&groups(), "par");
        assert_eq!(r.len(), 1);
        assert_eq!(r[0].1, ["Part", "TrussPart", "WedgePart"]);
        assert!(filter(&groups(), "zzz").is_empty());
    }

    #[test]
    fn recommendations_only_include_allowed_classes() {
        let db = sentez_reflection::embedded();
        let popup = InsertPopup::new(&db, InstanceId(1), "ScreenGui", Pos2::ZERO);
        assert!(popup.recommended.iter().any(|n| n == "Frame"));
        assert!(popup
            .recommended
            .iter()
            .all(|n| popup.groups.iter().any(|(_, v)| v.contains(n))));
    }
    #[test]
    fn part_is_searchable_outside_recommended_parents() {
        let db = sentez_reflection::embedded();
        let popup = InsertPopup::new(&db, InstanceId(1), "ServerScriptService", Pos2::ZERO);
        assert!(!popup.recommended.iter().any(|n| n == "Part"));
        assert!(filter(&popup.groups, "part")
            .iter()
            .any(|(_, items)| items.iter().any(|n| n == "Part")));
    }

    #[test]
    fn empty_query_keeps_every_category() {
        assert_eq!(filter(&groups(), "").len(), 2);
    }
}

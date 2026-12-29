use sentez_reflection::ClassDb;
use serde::Deserialize;
use std::{
    collections::HashMap,
    sync::{Arc, LazyLock},
};

#[derive(Deserialize)]
struct IconRule {
    class: String,
    icon: String,
    color: crate::config::Rgb,
}

#[derive(Deserialize)]
struct FamilyRule {
    base: String,
    icon: String,
    color: crate::config::Rgb,
}

#[derive(Deserialize)]
struct Fallback {
    icon: String,
    color: crate::config::Rgb,
}

#[derive(Deserialize)]
pub struct ClassIcons {
    icon: Vec<IconRule>,
    family: Vec<FamilyRule>,
    service: Fallback,
    fallback: Fallback,
}

embedded_toml!(
    class_icons,
    ClassIcons,
    "../../../../data/theme/class_icons.toml"
);

struct IconIndex {
    db: Arc<ClassDb>,
    icons: HashMap<String, (&'static str, crate::config::Rgb)>,
}

static INDEX: LazyLock<IconIndex> = LazyLock::new(|| {
    let db = sentez_reflection::embedded();
    let icons = db
        .classes()
        .map(|class| (class.name.clone(), resolve(&db, &class.name)))
        .collect();
    IconIndex { db, icons }
});

/// Icon name and colour for a class: its own entry, else its family, else the service/default glyph.
pub fn class_icon(db: &ClassDb, class: &str) -> (&'static str, crate::config::Rgb) {
    if std::ptr::eq(db, INDEX.db.as_ref()) {
        if let Some(&entry) = INDEX.icons.get(class) {
            return entry;
        }
    }
    resolve(db, class)
}

fn resolve(db: &ClassDb, class: &str) -> (&'static str, crate::config::Rgb) {
    let cfg = class_icons();
    if let Some(r) = cfg.icon.iter().find(|r| r.class == class) {
        return (&r.icon, r.color);
    }
    let ancestors: Vec<&str> = db.ancestry(class).map(|c| c.name.as_str()).collect();
    if let Some(r) = cfg
        .family
        .iter()
        .find(|r| ancestors.contains(&r.base.as_str()))
    {
        return (&r.icon, r.color);
    }
    if db.is_service(class) {
        return (&cfg.service.icon, cfg.service.color);
    }
    (&cfg.fallback.icon, cfg.fallback.color)
}

#[test]
fn cached_icons_preserve_rule_order_for_every_class() {
    let db = sentez_reflection::embedded();
    assert_eq!(INDEX.icons.len(), db.classes().count());
    for class in db.classes() {
        assert_eq!(class_icon(&db, &class.name), resolve(&db, &class.name));
    }
}

#[cfg(test)]
pub fn all_icon_names() -> Vec<&'static str> {
    let cfg = class_icons();
    cfg.icon
        .iter()
        .map(|r| r.icon.as_str())
        .chain(cfg.family.iter().map(|r| r.icon.as_str()))
        .chain([cfg.service.icon.as_str(), cfg.fallback.icon.as_str()])
        .collect()
}

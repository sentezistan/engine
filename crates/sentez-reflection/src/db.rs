use crate::defaults;
use crate::model::*;
use crate::schema::{ClassDef, EnumDef, ParamDef, Security};
use sentez_types::Variant;
use std::collections::HashMap;

/// Written into saved files as `api_version`.
const FORMAT_VERSION: u32 = 1;

pub struct ClassDb {
    pub version: String,
    classes: HashMap<String, ClassInfo>,
    enums: HashMap<String, EnumInfo>,
    /// class -> property -> default (only where a definition records one).
    defaults: HashMap<String, HashMap<String, Variant>>,
}

fn owned(tags: &[&str]) -> Vec<String> {
    tags.iter().map(|t| (*t).to_owned()).collect()
}

fn typed(category: ValueCategory, name: &str) -> ValueType {
    ValueType {
        category,
        name: name.to_owned(),
    }
}

fn param_infos(defs: &[ParamDef]) -> Vec<ParamInfo> {
    defs.iter()
        .map(|p| ParamInfo {
            name: p.name.to_owned(),
            ty: typed(p.category, p.ty),
            default: p.default.map(str::to_owned),
        })
        .collect()
}

fn member_info(name: &str, tags: &[&str], kind: MemberKind) -> MemberInfo {
    MemberInfo {
        name: name.to_owned(),
        kind,
        tags: owned(tags),
    }
}

fn from_def(def: &ClassDef) -> (ClassInfo, HashMap<String, Variant>) {
    let properties = def.properties.iter().map(|p| {
        let kind = MemberKind::Property {
            ty: typed(p.category, p.ty),
            read_only: p.tags.contains(&sentez_types::names::ReadOnly),
            studio_readable: p.category != ValueCategory::ExternalClass
                && matches!(p.read, Security::None | Security::PluginSecurity),
            can_save: p.save,
            category: p.group.to_owned(),
        };
        member_info(p.name, p.tags, kind)
    });
    let functions = def.functions.iter().map(|f| {
        let kind = MemberKind::Function {
            params: param_infos(f.params),
            returns: typed(f.returns.0, f.returns.1),
        };
        member_info(f.name, f.tags, kind)
    });
    let events = def.events.iter().map(|e| {
        let kind = MemberKind::Event {
            params: param_infos(e.params),
        };
        member_info(e.name, e.tags, kind)
    });
    let callbacks = def.callbacks.iter().map(|f| {
        let kind = MemberKind::Callback {
            params: param_infos(f.params),
            returns: typed(f.returns.0, f.returns.1),
        };
        member_info(f.name, f.tags, kind)
    });
    let info = ClassInfo {
        name: def.name.to_owned(),
        superclass: def.superclass.map(str::to_owned),
        tags: owned(def.tags),
        members: properties
            .chain(functions)
            .chain(events)
            .chain(callbacks)
            .collect(),
    };
    let defaults = def
        .properties
        .iter()
        .filter_map(|p| Some((p.name, p.default?)))
        .chain(def.defaults.iter().copied())
        .map(|(name, make)| (name.to_owned(), make()))
        .collect();
    (info, defaults)
}

impl ClassDb {
    /// Builds the database from the definitions in `classes/`.
    pub(crate) fn build(groups: &[&[ClassDef]], enums: &[EnumDef]) -> Self {
        let mut db = Self {
            version: FORMAT_VERSION.to_string(),
            classes: HashMap::new(),
            enums: HashMap::new(),
            defaults: HashMap::new(),
        };
        db.apply(groups);
        db.apply_enums(enums);
        db
    }

    /// Adds the classes of the definition groups.
    pub(crate) fn apply(&mut self, groups: &[&[ClassDef]]) {
        for def in groups.iter().flat_map(|group| group.iter()) {
            let (info, defaults) = from_def(def);
            self.defaults.insert(info.name.clone(), defaults);
            self.classes.insert(info.name.clone(), info);
        }
    }

    pub(crate) fn apply_enums(&mut self, defs: &[EnumDef]) {
        for def in defs {
            let items = def.items.iter().map(|&(name, value)| EnumItemInfo {
                name: name.to_owned(),
                value,
            });
            let info = EnumInfo {
                name: def.name.to_owned(),
                items: items.collect(),
            };
            self.enums.insert(info.name.clone(), info);
        }
    }

    pub fn class(&self, name: &str) -> Option<&ClassInfo> {
        self.classes.get(name)
    }
    pub fn classes(&self) -> impl Iterator<Item = &ClassInfo> {
        self.classes.values()
    }
    pub fn enum_info(&self, name: &str) -> Option<&EnumInfo> {
        self.enums.get(name)
    }
    pub fn enums(&self) -> impl Iterator<Item = &EnumInfo> {
        self.enums.values()
    }

    /// `class`, then each superclass up to `Instance`.
    pub fn ancestry<'a>(&'a self, class: &str) -> impl Iterator<Item = &'a ClassInfo> + 'a {
        let mut cur = self.classes.get(class);
        std::iter::from_fn(move || {
            let c = cur?;
            cur = c.superclass.as_deref().and_then(|s| self.classes.get(s));
            Some(c)
        })
    }

    pub fn is_a(&self, class: &str, base: &str) -> bool {
        self.ancestry(class).any(|c| c.name == base)
    }

    pub fn is_creatable(&self, class: &str) -> bool {
        self.class(class)
            .is_some_and(|c| !c.has_tag(sentez_types::text::get("reflection_db.notcreatable")))
    }

    pub fn is_service(&self, class: &str) -> bool {
        self.class(class)
            .is_some_and(|c| c.has_tag(sentez_types::text::get("reflection_db.service")))
    }

    pub fn find_member(&self, class: &str, name: &str) -> Option<(&ClassInfo, &MemberInfo)> {
        self.ancestry(class)
            .find_map(|c| c.member(name).map(|m| (c, m)))
    }

    /// Declared type of a property, searched up the inheritance chain.
    pub fn property_type(&self, class: &str, name: &str) -> Option<&ValueType> {
        match &self.find_member(class, name)?.1.kind {
            MemberKind::Property { ty, .. } => Some(ty),
            _ => None,
        }
    }

    /// All properties (own and inherited), base classes first, as shown in Properties.
    pub fn properties(&self, class: &str) -> Vec<&MemberInfo> {
        let chain: Vec<_> = self.ancestry(class).collect();
        chain
            .into_iter()
            .rev()
            .flat_map(|c| c.members.iter())
            .filter(|m| m.is_property())
            .collect()
    }

    pub fn default_value(&self, class: &str, prop: &str) -> Option<Variant> {
        for c in self.ancestry(class) {
            if let Some(v) = self.defaults.get(&c.name).and_then(|d| d.get(prop)) {
                return Some(v.clone());
            }
        }
        let ty = self.property_type(class, prop)?;
        Some(defaults::zero_value(ty))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_inherits_instance_name() {
        let db = crate::embedded();
        assert!(db.is_a("Part", "BasePart"));
        assert!(db.is_a("Part", "Instance"));
        assert!(db.find_member("Part", "Name").is_some());
        assert!(db.is_service("Workspace"));
        assert!(db.is_creatable("Part"));
        assert!(!db.is_creatable("Workspace"));
    }

    #[test]
    fn part_defaults_match_studio() {
        let db = crate::embedded();
        assert_eq!(
            db.default_value("Part", "Anchored"),
            Some(Variant::Bool(false))
        );
        assert_eq!(
            db.default_value("Part", "CanCollide"),
            Some(Variant::Bool(true))
        );
        assert!(db
            .enum_info("Material")
            .unwrap()
            .by_name("Plastic")
            .is_some());
    }
}

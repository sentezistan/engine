use crate::defaults;
use crate::model::*;
use crate::raw::*;
use crate::schema::{ClassDef, EnumDef, ParamDef, Security};
use sentez_types::Variant;
use std::collections::HashMap;

#[derive(Debug, thiserror::Error)]
pub enum ReflectionError {
    #[error("invalid schema: {0}")]
    Parse(#[from] serde_json::Error),
}

/// The raw text of the schema files in `data/schema/`.
pub struct SchemaSources<'a> {
    pub classes: &'a str,
    pub enums: &'a str,
    pub defaults: &'a str,
    pub overrides: &'a str,
}

pub struct ClassDb {
    pub version: String,
    classes: HashMap<String, ClassInfo>,
    enums: HashMap<String, EnumInfo>,
    /// class -> property -> default (only what the defaults file records).
    defaults: HashMap<String, HashMap<String, Variant>>,
}

fn value_type(raw: &RawValueType) -> ValueType {
    let category = match raw.category.as_str() {
        "Class" => ValueCategory::Class,
        "Enum" => ValueCategory::Enum,
        "DataType" => ValueCategory::DataType,
        "Group" => ValueCategory::Group,
        _ => ValueCategory::Primitive,
    };
    ValueType {
        category,
        name: raw.name.clone(),
    }
}

fn params(raw: &[RawParam]) -> Vec<ParamInfo> {
    raw.iter()
        .map(|p| ParamInfo {
            name: p.name.clone(),
            ty: value_type(&p.ty),
            default: p.default.clone(),
        })
        .collect()
}

fn void() -> ValueType {
    ValueType {
        category: ValueCategory::Primitive,
        name: "void".into(),
    }
}

fn member(raw: RawMember) -> Option<MemberInfo> {
    let kind = match raw.kind.as_str() {
        "Property" => MemberKind::Property {
            ty: value_type(raw.ty.as_ref()?),
            read_only: raw.tags.iter().any(|t| t == "ReadOnly"),
            studio_readable: matches!(raw.security_read.as_str(), "" | "None" | "PluginSecurity"),
            can_save: raw.can_save,
            category: raw
                .category
                .clone()
                .unwrap_or_else(|| sentez_types::names::Data.into()),
        },
        "Function" => MemberKind::Function {
            params: params(&raw.params),
            returns: raw.returns.first().map(value_type).unwrap_or_else(void),
        },
        "Event" => MemberKind::Event {
            params: params(&raw.params),
        },
        "Callback" => MemberKind::Callback {
            params: params(&raw.params),
            returns: raw.returns.first().map(value_type).unwrap_or_else(void),
        },
        _ => return None,
    };
    Some(MemberInfo {
        name: raw.name,
        kind,
        tags: raw.tags,
    })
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
            studio_readable: matches!(p.read, Security::None | Security::PluginSecurity),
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
    pub fn from_schema(sources: &SchemaSources) -> Result<Self, ReflectionError> {
        let raw: RawClasses = serde_json::from_str(sources.classes)?;
        let raw_enums: RawEnums = serde_json::from_str(sources.enums)?;
        let version = raw.version.to_string();

        let classes: HashMap<_, _> = raw
            .classes
            .into_iter()
            .map(|c| {
                let info = ClassInfo {
                    name: c.name.clone(),
                    superclass: c.superclass.filter(|s| s != "<<<ROOT>>>"),
                    tags: c.tags,
                    members: c.members.into_iter().filter_map(member).collect(),
                };
                (c.name, info)
            })
            .collect();

        let enums = raw_enums
            .enums
            .into_iter()
            .map(|e| {
                let info = EnumInfo {
                    name: e.name.clone(),
                    items: e
                        .items
                        .into_iter()
                        .map(|i| EnumItemInfo {
                            name: i.name,
                            value: i.value,
                        })
                        .collect(),
                };
                (e.name, info)
            })
            .collect();

        let mut db = Self {
            version,
            classes,
            enums,
            defaults: HashMap::new(),
        };
        db.load_defaults(sources.defaults, sources.overrides)?;
        Ok(db)
    }

    fn load_defaults(&mut self, json: &str, overrides: &str) -> Result<(), ReflectionError> {
        let file: RawDefaultsFile = serde_json::from_str(json)?;
        let mut table: HashMap<String, HashMap<String, Variant>> = HashMap::new();
        for (class, data) in file.classes {
            let mut props = HashMap::new();
            for (prop, raw) in data {
                let Some((_, m)) = self.find_member(&class, &prop) else {
                    continue;
                };
                if let MemberKind::Property { ty, .. } = &m.kind {
                    if let Some(v) = defaults::convert(&raw, ty) {
                        props.insert(prop, v);
                    }
                }
            }
            table.insert(class, props);
        }
        let overrides: serde_json::Value = serde_json::from_str(overrides)?;
        for (class, props) in overrides.as_object().into_iter().flatten() {
            for (prop, value) in props.as_object().into_iter().flatten() {
                let ty = match self.find_member(class, prop).map(|(_, m)| &m.kind) {
                    Some(MemberKind::Property { ty, .. }) => ty.name.as_str(),
                    _ => continue,
                };
                let variant = match value {
                    serde_json::Value::String(s)
                        if matches!(ty, "Content" | sentez_types::names::ContentId) =>
                    {
                        Variant::Content(s.clone())
                    }
                    serde_json::Value::Number(n) if ty == "int" => {
                        Variant::Int(n.as_i64().unwrap_or_default())
                    }
                    serde_json::Value::Bool(b) => Variant::Bool(*b),
                    serde_json::Value::Number(n) => Variant::Float(n.as_f64().unwrap_or(0.0)),
                    serde_json::Value::String(s) => Variant::String(s.clone()),
                    _ => continue,
                };
                if self.find_member(class, prop).is_some() {
                    table
                        .entry(class.clone())
                        .or_default()
                        .insert(prop.clone(), variant);
                }
            }
        }
        self.defaults = table;
        Ok(())
    }

    /// Replaces the classes that are defined in code.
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
            .is_some_and(|c| !c.has_tag("NotCreatable"))
    }

    pub fn is_service(&self, class: &str) -> bool {
        self.class(class).is_some_and(|c| c.has_tag("Service"))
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

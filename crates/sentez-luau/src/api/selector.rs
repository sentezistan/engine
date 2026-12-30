//! Shared filters for QueryDescendants and live collections.
use sentez_dom::DataModel;
use sentez_types::{text, InstanceId, Variant};

enum Filter {
    Class(String),
    Name(String),
    Tag(String),
    Field {
        key: String,
        attribute: bool,
        expected: Option<String>,
    },
}

struct Branch {
    direct: bool,
    filters: Vec<Filter>,
}

pub(super) struct Selector(Vec<Branch>);

fn invalid() -> mlua::Error {
    mlua::Error::runtime(text::get("luau_collection.bad_query"))
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, b'_' | b'-'))
}

impl Branch {
    fn parse(source: &str) -> mlua::Result<Self> {
        let source = source.trim();
        let (direct, mut rest) = if let Some(s) = source.strip_prefix(">>") {
            (false, s.trim_start())
        } else if let Some(s) = source.strip_prefix('>') {
            (true, s.trim_start())
        } else {
            (false, source)
        };
        let mut filters = Vec::new();
        while !rest.is_empty() {
            if let Some(s) = rest.strip_prefix('[') {
                let (field, tail) = s.split_once(']').ok_or_else(invalid)?;
                let field = field.trim();
                let attribute = field.starts_with('$');
                let field = field.strip_prefix('$').unwrap_or(field);
                let (key, expected) = match field.split_once('=') {
                    Some((name, value)) => {
                        let value = value.trim();
                        let raw = match value.strip_prefix('"') {
                            Some(s) => s.strip_suffix('"').ok_or_else(invalid)?,
                            None if identifier(value) || value.parse::<f64>().is_ok() => value,
                            _ => return Err(invalid()),
                        };
                        (name.trim(), Some(raw.to_owned()))
                    }
                    None if attribute => (field, None),
                    _ => return Err(invalid()),
                };
                if !identifier(key) {
                    return Err(invalid());
                }
                filters.push(Filter::Field {
                    key: key.to_owned(),
                    attribute,
                    expected,
                });
                rest = tail;
                continue;
            }
            let (make, token): (fn(String) -> Filter, &str) = match rest.as_bytes()[0] {
                b'.' => (Filter::Tag, &rest[1..]),
                b'#' => (Filter::Name, &rest[1..]),
                _ if filters.is_empty() => (Filter::Class, rest),
                _ => return Err(invalid()),
            };
            let end = token.find(['.', '#', '[']).unwrap_or(token.len());
            if !identifier(&token[..end]) {
                return Err(invalid());
            }
            filters.push(make(token[..end].into()));
            rest = &token[end..];
        }
        if filters.is_empty() {
            return Err(invalid());
        }
        Ok(Self { direct, filters })
    }
}

impl Filter {
    fn matches(&self, dm: &DataModel, id: InstanceId) -> bool {
        match self {
            Self::Class(class) => dm.is_a(id, class),
            Self::Name(name) => dm.name(id) == name,
            Self::Tag(tag) => dm.has_tag(id, tag),
            Self::Field {
                key,
                attribute,
                expected,
            } => {
                let value = if *attribute {
                    dm.attribute(id, key).cloned()
                } else {
                    dm.property(id, key)
                };
                let Some(value) = value else { return false };
                let Some(expected) = expected else {
                    return true;
                };
                match value {
                    Variant::Bool(v) => expected.parse::<bool>() == Ok(v),
                    Variant::String(v) | Variant::Content(v) => &v == expected,
                    other => other
                        .as_f64()
                        .is_some_and(|v| expected.parse::<f64>() == Ok(v)),
                }
            }
        }
    }
}

impl Selector {
    pub(super) fn parse(source: &str) -> mlua::Result<Self> {
        if source.trim().is_empty() {
            return Err(mlua::Error::runtime(text::get("luau_collection.empty")));
        }
        source
            .split(',')
            .map(Branch::parse)
            .collect::<mlua::Result<Vec<_>>>()
            .map(Self)
    }

    pub(super) fn matches(&self, dm: &DataModel, root: InstanceId, id: InstanceId) -> bool {
        dm.is_descendant_of(id, root) && self.matches_in_root(dm, root, id)
    }

    fn matches_in_root(&self, dm: &DataModel, root: InstanceId, id: InstanceId) -> bool {
        self.0.iter().any(|branch| {
            (!branch.direct || dm.parent(id) == Some(root))
                && branch.filters.iter().all(|f| f.matches(dm, id))
        })
    }

    pub(super) fn select(&self, dm: &DataModel, root: InstanceId) -> Vec<InstanceId> {
        let mut ids = if self.0.iter().all(|b| b.direct) {
            dm.children(root).to_vec()
        } else {
            dm.descendants(root)
        };
        ids.retain(|&id| self.matches_in_root(dm, root, id));
        ids
    }
}

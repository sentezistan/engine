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
        expected: Option<Comparison>,
    },
}

enum Comparison {
    Equal {
        raw: String,
        number: Option<f64>,
        boolean: Option<bool>,
    },
    Less(f64),
    AtMost(f64),
    Greater(f64),
    AtLeast(f64),
}

impl Comparison {
    fn parse(source: &str) -> mlua::Result<Self> {
        if let Some(value) = source.strip_prefix('=') {
            let value = value.trim();
            let raw = match value.strip_prefix('"') {
                Some(s) => s
                    .strip_suffix('"')
                    .filter(|s| !s.contains('"'))
                    .ok_or_else(invalid)?,
                None if identifier(value) || value.parse::<f64>().is_ok() => value,
                _ => return Err(invalid()),
            };
            return Ok(Self::Equal {
                raw: raw.to_owned(),
                number: raw.parse().ok(),
                boolean: raw.parse().ok(),
            });
        }
        let (op, rest) = source.split_at(if source.as_bytes().get(1) == Some(&b'=') {
            2
        } else {
            1
        });
        let limit = rest
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|x| x.is_finite())
            .ok_or_else(invalid)?;
        match op {
            "<" => Ok(Self::Less(limit)),
            "<=" => Ok(Self::AtMost(limit)),
            ">" => Ok(Self::Greater(limit)),
            ">=" => Ok(Self::AtLeast(limit)),
            _ => Err(invalid()),
        }
    }

    fn matches(&self, value: &Variant) -> bool {
        match self {
            Self::Equal {
                raw,
                number,
                boolean,
            } => match value {
                Variant::Bool(v) => Some(*v) == *boolean,
                Variant::String(v) | Variant::Content(v) => v == raw,
                other => number.is_some() && other.as_f64() == *number,
            },
            Self::Less(limit) => value.as_f64().is_some_and(|x| x < *limit),
            Self::AtMost(limit) => value.as_f64().is_some_and(|x| x <= *limit),
            Self::Greater(limit) => value.as_f64().is_some_and(|x| x > *limit),
            Self::AtLeast(limit) => value.as_f64().is_some_and(|x| x >= *limit),
        }
    }
}

fn outside_quotes(delimiter: char) -> impl FnMut(char) -> bool {
    let mut quoted = false;
    move |ch| {
        if ch == '"' {
            quoted = !quoted;
        }
        !quoted && ch == delimiter
    }
}

struct Branch {
    direct: bool,
    filters: Vec<Filter>,
}

pub(super) struct Selector {
    branches: Vec<Branch>,
    reads_properties: bool,
    reads_names: bool,
}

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
                let (field, tail) = s.split_once(outside_quotes(']')).ok_or_else(invalid)?;
                let field = field.trim();
                let attribute = field.starts_with('$');
                let field = field.strip_prefix('$').unwrap_or(field);
                let (key, expected) = match field.find(['=', '<', '>']) {
                    Some(i) => (field[..i].trim(), Some(Comparison::parse(&field[i..])?)),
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
                let check =
                    |value: &Variant| expected.as_ref().is_none_or(|test| test.matches(value));
                if *attribute {
                    dm.attribute(id, key).is_some_and(check)
                } else {
                    dm.property(id, key).as_ref().is_some_and(check)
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
        let branches = source
            .split(outside_quotes(','))
            .map(Branch::parse)
            .collect::<mlua::Result<Vec<_>>>()?;
        let mut reads_properties = false;
        let mut reads_names = false;
        for filter in branches.iter().flat_map(|branch| &branch.filters) {
            match filter {
                Filter::Name(_) => reads_names = true,
                Filter::Field {
                    attribute: false, ..
                } => reads_properties = true,
                _ => {}
            }
        }
        Ok(Self {
            branches,
            reads_properties,
            reads_names,
        })
    }

    // Computed properties may change under a different backing property's name.
    pub(super) fn depends_on_property(&self, name: &str) -> bool {
        self.reads_properties || (self.reads_names && name == sentez_types::names::Name)
    }

    pub(super) fn matches(&self, dm: &DataModel, root: InstanceId, id: InstanceId) -> bool {
        dm.is_descendant_of(id, root) && self.matches_in_root(dm, root, id)
    }

    fn matches_in_root(&self, dm: &DataModel, root: InstanceId, id: InstanceId) -> bool {
        self.branches.iter().any(|branch| {
            (!branch.direct || dm.parent(id) == Some(root))
                && branch.filters.iter().all(|f| f.matches(dm, id))
        })
    }

    pub(super) fn select(&self, dm: &DataModel, root: InstanceId) -> Vec<InstanceId> {
        let mut ids = if self.branches.iter().all(|b| b.direct) {
            dm.children(root).to_vec()
        } else {
            dm.descendants(root)
        };
        ids.retain(|&id| self.matches_in_root(dm, root, id));
        ids
    }
}

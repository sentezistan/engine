//! A proposal is data. No provider text is evaluated as a Studio command.
use crate::{config, parenting, session::EditorSession, tree_ops};
use sentez_dom::DataModel;
use sentez_reflection::ValueCategory;
use sentez_types::{names as n, InstanceId, Variant};
use serde::Deserialize;
use std::collections::BTreeMap;

type Properties = BTreeMap<String, serde_json::Value>;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "lowercase", deny_unknown_fields)]
pub(super) enum Operation {
    Create {
        id: String,
        class: String,
        parent: String,
        #[serde(default)]
        properties: Properties,
    },
    Set {
        target: usize,
        properties: Properties,
    },
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Plan {
    pub message: String,
    #[serde(default)]
    pub more: bool,
    #[serde(default)]
    pub operations: Vec<Operation>,
}

impl Plan {
    pub fn append(&mut self, part: Self) -> Result<(), String> {
        if self.operations.len() + part.operations.len() > config::assistant().operation_limit {
            return Err(config::ui_text().assistant.invalid.clone());
        }
        if !self.message.is_empty() {
            self.message.push('\n');
        }
        self.message.push_str(&part.message);
        self.operations.extend(part.operations);
        Ok(())
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        // Models often wrap the object in a fence or a sentence.
        let text = text.trim();
        let body = text
            .find('{')
            .zip(text.rfind('}'))
            .and_then(|(start, end)| text.get(start..=end))
            .unwrap_or(text);
        serde_json::from_str::<Self>(body)
            .ok()
            .filter(|p| p.operations.len() <= config::assistant().operation_limit)
            .ok_or_else(|| config::ui_text().assistant.invalid.clone())
    }
}

#[derive(PartialEq)]
pub(super) struct Snapshot {
    epoch: u64,
    revision: u64,
    pub selection: Vec<InstanceId>,
    pub source: bool,
    included_sources: Vec<InstanceId>,
}

impl Snapshot {
    pub fn new(s: &EditorSession, source: bool) -> Self {
        let limits = config::assistant();
        let dm = s.dm.borrow();
        let selection: Vec<_> = s
            .selection
            .iter()
            .take(limits.selection_limit)
            .copied()
            .collect();
        let mut remaining = limits.selection_source_bytes;
        let mut included_sources = Vec::new();
        if source {
            for &id in &selection {
                if let Some(code) = super::context::source(&dm, id) {
                    if code.len() <= limits.source_limit && code.len() <= remaining {
                        remaining -= code.len();
                        included_sources.push(id);
                    }
                }
            }
        }
        Self {
            epoch: s.documents.epoch,
            revision: dm.revision(),
            selection,
            source,
            included_sources,
        }
    }

    pub fn apply(&self, s: &mut EditorSession, plan: &Plan) -> Result<(), String> {
        let t = &config::ui_text().assistant;
        if s.is_playing() || *self != Self::new(s, self.source) {
            return Err(t.stale.clone());
        }
        let (objects, script) = s.try_edit(&t.undo, |dm| self.stage(dm, plan))?;
        s.selection = objects;
        if let Some(id) = script {
            s.open_script(id);
        }
        Ok(())
    }
    pub(super) fn preview(&self, s: &EditorSession, plan: &Plan) -> Result<(), String> {
        if *self != Self::new(s, self.source) {
            return Err(config::ui_text().assistant.stale.clone());
        }
        self.stage(&mut s.dm.borrow().clone(), plan).map(|_| ())
    }
    fn stage(
        &self,
        dm: &mut DataModel,
        plan: &Plan,
    ) -> Result<(Vec<InstanceId>, Option<InstanceId>), String> {
        let t = &config::ui_text().assistant;
        let mut refs = BTreeMap::new();
        for (index, id) in self.selection.iter().enumerate() {
            if !dm.is_in_game(*id) {
                return Err(t.stale.clone());
            }
            refs.insert(format!("@{index}"), *id);
        }
        let mut scripts = std::collections::HashSet::new();
        let mut script = None;
        let mut objects = Vec::new();
        for (index, operation) in plan.operations.iter().enumerate() {
            let failure = |reason: String| format!("{} {}: {reason}", t.op_label, index + 1);
            let (object, properties) = match operation {
                Operation::Create {
                    id,
                    class,
                    parent,
                    properties,
                } => {
                    let created = create(dm, &refs, id, class, parent).map_err(failure)?;
                    refs.insert(id.clone(), created);
                    (created, properties)
                }
                Operation::Set { target, properties } => {
                    let object = *self
                        .selection
                        .get(*target)
                        .ok_or_else(|| failure(format!("{}: @{target}", t.bad_target)))?;
                    if properties.contains_key(n::Source)
                        && (!scripts.insert(object) || !self.includes_source(object))
                    {
                        return Err(t.no_source.clone());
                    }
                    (object, properties)
                }
            };
            write_properties(dm, object, properties, &refs).map_err(failure)?;
            if properties.contains_key(n::Source) {
                script = Some(object);
            }
            if !objects.contains(&object) {
                objects.push(object);
            }
        }
        Ok((objects, script))
    }

    pub fn includes_source(&self, id: InstanceId) -> bool {
        self.included_sources.contains(&id)
    }
}

fn create(
    dm: &mut DataModel,
    refs: &BTreeMap<String, InstanceId>,
    id: &str,
    class: &str,
    parent: &str,
) -> Result<InstanceId, String> {
    let t = &config::ui_text().assistant;
    if id.trim().is_empty()
        || id.starts_with('@')
        || refs.contains_key(id)
        || dm.db().is_service(id)
    {
        return Err(format!("{}: {id}", t.bad_id));
    }
    if !parenting::insertable(dm.db(), class) || !dm.db().is_creatable(class) {
        return Err(format!("{}: {class}", t.bad_class));
    }
    let container =
        resolve(dm, refs, parent).ok_or_else(|| format!("{}: {parent}", t.missing_parent))?;
    tree_ops::create_default(dm, class, container)
}

fn resolve(
    dm: &mut DataModel,
    refs: &BTreeMap<String, InstanceId>,
    path: &str,
) -> Option<InstanceId> {
    let path = path.trim();
    if let Some(&id) = refs.get(path) {
        return Some(id);
    }
    let mut parts = path.split('.');
    let mut base = parts.next()?;
    if config::assistant()
        .root_names
        .iter()
        .any(|name| name.eq_ignore_ascii_case(base))
    {
        base = parts.next()?
    }
    let service = if dm.db().is_service(base) {
        Some(base.to_owned())
    } else {
        dm.db()
            .classes()
            .find(|c| c.name.eq_ignore_ascii_case(base) && dm.db().is_service(&c.name))
            .map(|c| c.name.clone())
    };
    let mut object = if let Some(class) = service {
        dm.get_service(&class).ok()?
    } else if config::insertables().iter().any(|item| item.parent == base) {
        crate::session::find_container(dm, base)?
    } else {
        *refs.get(base)?
    };
    for name in parts {
        let mut matches = dm
            .children(object)
            .iter()
            .copied()
            .filter(|&child| dm.name(child) == name);
        object = matches.next()?;
        if matches.next().is_some() {
            return None;
        }
    }
    Some(object)
}
fn write_properties(
    dm: &mut DataModel,
    object: InstanceId,
    props: &Properties,
    refs: &BTreeMap<String, InstanceId>,
) -> Result<(), String> {
    let blocked = &config::ui_text().assistant.blocked;
    let class = dm.class(object).ok_or_else(|| blocked.clone())?.to_owned();
    for (name, raw) in props {
        let t = &config::ui_text().assistant;
        let invalid = || format!("{}: {class}.{name}", t.bad_value);
        if name.eq_ignore_ascii_case(n::Parent) {
            return Err(t.bad_parent.clone());
        }
        if raw.as_str().is_some_and(super::task::blocked) {
            return Err(t.unsupported_asset.clone());
        }
        if !finite(raw) {
            return Err(invalid());
        }
        let ty = dm.db().property_type(&class, name).ok_or_else(invalid)?;
        let value = if ty.category == ValueCategory::Class {
            let path = raw.as_str().ok_or_else(invalid)?;
            let expected = ty.name.clone();
            let target = resolve(dm, refs, path)
                .filter(|&id| dm.is_a(id, &expected))
                .ok_or_else(|| {
                    t.bad_ref
                        .replace("{property}", &format!("{class}.{name}"))
                        .replace("{type}", &expected)
                        .replace("{path}", path)
                })?;
            Variant::Ref(Some(target))
        } else {
            let input = serde_json::from_value(raw.clone()).map_err(|_| invalid())?;
            sentez_project::textprops::parse(dm.db(), &class, name, &input)?
        };
        if name == n::Source {
            let Variant::String(source) = &value else {
                return Err(invalid());
            };
            if let Some(issue) = sentez_luau::check_syntax(source) {
                return Err(format!("{class}.{name}:{}: {}", issue.line, issue.message));
            }
        }
        dm.set_property(object, name, value)
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn finite(raw: &serde_json::Value) -> bool {
    match raw {
        serde_json::Value::Number(n) => n.as_f64().is_some_and(|x| (x as f32).is_finite()),
        serde_json::Value::Array(items) => items.iter().all(finite),
        serde_json::Value::String(_) | serde_json::Value::Bool(_) => true,
        _ => false,
    }
}

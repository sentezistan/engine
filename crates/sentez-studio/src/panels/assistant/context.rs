//! Bound each optional context source independently.
use super::plan::Snapshot;
use crate::{config, session::EditorSession};
use sentez_reflection::{ClassDb, MemberKind};
use sentez_types::{names as n, Variant};
use serde_json::{json, Value};
use std::{collections::BTreeMap, sync::LazyLock};

fn fields(db: &ClassDb, class: &str) -> BTreeMap<String, String> {
    db.properties(class)
        .into_iter()
        .filter_map(|m| {
            let MemberKind::Property {
                ty,
                read_only: false,
                ..
            } = &m.kind
            else {
                return None;
            };
            (m.is_scriptable() && m.name != n::Parent).then(|| (m.name.clone(), ty.name.clone()))
        })
        .collect()
}

static GUIDE: LazyLock<String> = LazyLock::new(|| {
    let db = sentez_reflection::embedded();
    let defaults: BTreeMap<_, _> = config::insertables()
        .iter()
        .map(|i| (&i.class, &i.parent))
        .collect();
    let methods: BTreeMap<_, _> = sentez_luau::coverage_report()
        .by_class
        .into_iter()
        .filter(|(_, c)| !c.implemented.is_empty())
        .map(|(k, c)| (k, c.implemented))
        .collect();
    let api = json!({"suggestedParents":defaults,"implementedMethods":methods,
        "part":fields(&db,n::Part),"operationLimit":config::assistant().operation_limit});
    format!(
        "{}\n{api}",
        include_str!("../../../../../docs/ASSISTANT.md")
    )
});

#[derive(Default)]
pub(super) struct Options {
    pub tree: bool,
    pub errors: bool,
    pub multi: bool,
}

fn hierarchy(dm: &sentez_dom::DataModel) -> Value {
    let limits = config::assistant();
    let mut queue = std::collections::VecDeque::from([(dm.root(), None::<usize>)]);
    let mut rows = Vec::new();
    let mut truncated = false;
    while let Some((object, parent)) = queue.pop_front() {
        let index = rows.len();
        let name: String = dm.name(object).chars().take(limits.name_limit).collect();
        rows.push(json!({"name":name,"class":dm.class(object),"parentIndex":parent}));
        let children = dm.children(object);
        let available = limits.tree_limit.saturating_sub(rows.len() + queue.len());
        truncated |= children.len() > available;
        queue.extend(
            children
                .iter()
                .take(available)
                .map(|&child| (child, Some(index))),
        );
    }
    json!({"nodes":rows,"truncated":truncated})
}

pub(super) fn messages(
    s: &EditorSession,
    snapshot: &Snapshot,
    agent: bool,
    history: &[(String, String)],
    prompt: &str,
    options: &Options,
) -> Vec<Value> {
    let dm = s.dm.borrow();
    let mut schema = BTreeMap::new();
    let selection: Vec<_> = snapshot
        .selection
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let class = dm.class(id).unwrap_or_default();
            schema
                .entry(class.to_owned())
                .or_insert_with(|| fields(dm.db(), class));
            let mut item = json!({"index":index,"path":dm.full_name(id),"class":class});
            for name in [n::Position, n::Size] {
                if let Some(Variant::Vector3(v)) = dm.property(id, name) {
                    item[name] = json!([v.x, v.y, v.z]);
                }
            }
            if snapshot.source {
                if let Some(Variant::String(code)) = dm.property(id, n::Source) {
                    let limit = config::assistant().source_limit;
                    if code.len() <= limit {
                        if let Some(issue) = sentez_luau::check_syntax(&code) {
                            item["syntaxError"] =
                                json!({"line":issue.line,"message":issue.message});
                        }
                        item[n::Source] = json!(code);
                    } else {
                        item["sourceOmitted"] = json!(true);
                    }
                }
            }
            item
        })
        .collect();
    let mode = if agent { "agent" } else { "plan" };
    let mut messages = vec![json!({"role":"system","content":&*GUIDE})];
    for (user, reply) in history {
        messages.push(json!({"role":"user","content":user}));
        messages.push(json!({"role":"assistant","content":reply}));
    }
    let mut data = json!({"mode":mode,"selection":selection,"properties":schema,"request":prompt});
    let limits = config::assistant();
    data["maxCalls"] = json!(if agent && options.multi {
        limits.step_limit
    } else {
        1
    });
    if options.tree {
        data["hierarchy"] = hierarchy(&dm);
    }
    if options.errors {
        data["diagnostics"] = s.log.with_lines(|lines| {
            let recent = lines
                .iter()
                .rev()
                .filter(|line| {
                    matches!(
                        line.kind,
                        sentez_luau::LogKind::Error | sentez_luau::LogKind::Warning
                    )
                })
                .take(limits.log_limit)
                .map(|line| {
                    let text: String = line.text.chars().take(limits.log_chars).collect();
                    json!({"kind":format!("{:?}",line.kind),"text":text})
                })
                .collect();
            Value::Array(recent)
        });
    }
    messages.push(json!({"role":"user","content":data.to_string()}));
    messages
}

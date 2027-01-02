//! What every request tells the model about the place, with a limit on each part.
use super::plan::Snapshot;
use crate::{config, session::EditorSession};
use sentez_reflection::{ClassDb, MemberKind};
use sentez_types::{names as n, InstanceId, Variant};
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

static METHODS: LazyLock<BTreeMap<String, Vec<String>>> = LazyLock::new(|| {
    sentez_luau::coverage_report()
        .by_class
        .into_iter()
        .filter(|(_, c)| !c.implemented.is_empty())
        .map(|(k, c)| (k, c.implemented))
        .collect()
});
static GUIDE: LazyLock<String> = LazyLock::new(|| {
    let db = sentez_reflection::embedded();
    let defaults: BTreeMap<_, _> = config::insertables()
        .iter()
        .map(|i| (&i.class, &i.parent))
        .collect();
    let methods = &*METHODS;
    let classes: Vec<_> = db.classes().map(|c| &c.name).collect();
    let services: Vec<_> = classes.iter().filter(|name| db.is_service(name)).collect();
    let api = json!({"classes":classes,"services":services,"suggestedParents":defaults,"implementedMethods":methods,
        "part":fields(&db,n::Part),"operationLimit":config::assistant().operation_limit});
    format!(
        "{}\n{api}",
        include_str!("../../../../../docs/ASSISTANT.md")
    )
});

type Node = (InstanceId, Option<usize>);
pub(super) fn nodes(dm: &sentez_dom::DataModel) -> (Vec<Node>, bool) {
    let limits = config::assistant();
    let mut queue = std::collections::VecDeque::from([(dm.root(), None::<usize>)]);
    let mut rows = Vec::new();
    let mut truncated = false;
    while let Some((object, parent)) = queue.pop_front() {
        let index = rows.len();
        rows.push((object, parent));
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
    (rows, truncated)
}
fn hierarchy(dm: &sentez_dom::DataModel) -> Value {
    let (nodes, truncated) = nodes(dm);
    let rows = nodes
        .into_iter()
        .map(|(object, parent)| {
            let name: String = dm
                .name(object)
                .chars()
                .take(config::assistant().name_limit)
                .collect();
            json!({"name":name,"class":dm.class(object),"parentIndex":parent})
        })
        .collect::<Vec<_>>();
    json!({"nodes":rows,"truncated":truncated})
}

pub(super) fn messages(
    s: &EditorSession,
    snapshot: &Snapshot,
    agent: bool,
    history: &super::History,
    prompt: &str,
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
    let turns = &history.turns;
    for (user, reply) in &turns[turns
        .len()
        .saturating_sub(config::assistant().history_limit)..]
    {
        messages.push(json!({"role":"user","content":user}));
        messages.push(json!({"role":"assistant","content":reply}));
    }
    let mut data = json!({"mode":mode,"selection":selection,"properties":schema,"request":prompt});
    let limits = config::assistant();
    if let Some(outline) = &history.outline {
        data["activePlan"] = json!(outline);
    }
    data["maxCalls"] = json!(limits.tool_limit + if agent { limits.step_limit } else { 1 });
    data["hierarchy"] = hierarchy(&dm);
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
    messages.push(json!({"role":"user","content":data.to_string()}));
    messages
}
pub(super) fn api(classes: &[String]) -> Value {
    let db = sentez_reflection::embedded();
    let mut result = BTreeMap::new();
    for class in classes.iter().take(config::assistant().tool_classes) {
        if db.class(class).is_none() {
            result.insert(class, Value::Null);
            continue;
        }
        let mut members = BTreeMap::new();
        for parent in db.ancestry(class) {
            for member in parent.members.iter().filter(|m| m.is_scriptable()) {
                let params = match &member.kind {
                    MemberKind::Function { params, .. } | MemberKind::Event { params } => params
                        .iter()
                        .map(|p| (&p.name, &p.ty.name))
                        .collect::<Vec<_>>(),
                    _ => Vec::new(),
                };
                let info = match &member.kind {
                    MemberKind::Property { ty, read_only, .. } => {
                        let mut info = json!({"type":ty.name,"readOnly":read_only,"default":db.default_value(class,&member.name)});
                        if let Some(items) = db.enum_info(&ty.name) {
                            info["choices"] = json!(items
                                .items
                                .iter()
                                .map(|item| &item.name)
                                .collect::<Vec<_>>());
                        }
                        info
                    }
                    MemberKind::Event { .. } => json!({"event":params}),
                    MemberKind::Function { returns, .. } => {
                        let implemented = METHODS
                            .get(&parent.name)
                            .is_some_and(|names| names.contains(&member.name));
                        json!({"implemented":implemented,"declaredOn":parent.name,"params":params,"returns":returns.name})
                    }
                    _ => continue,
                };
                members.entry(&member.name).or_insert(info);
            }
        }
        result.insert(class,json!({"ancestry":db.ancestry(class).map(|c|&c.name).collect::<Vec<_>>(),"creatable":db.is_creatable(class),"service":db.is_service(class),"members":members}));
    }
    json!(result)
}

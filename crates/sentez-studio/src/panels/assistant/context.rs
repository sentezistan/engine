//! What every request tells the model about the place, with a limit on each part.
use super::plan::Snapshot;
use crate::{config, session::EditorSession};
use sentez_reflection::{ClassDb, MemberKind};
use sentez_types::{names as n, InstanceId, Variant};
use serde_json::{json, Value};
use std::{
    borrow::Cow,
    collections::{BTreeMap, HashSet},
    sync::LazyLock,
};

/// Large scripts must be sized before copying them into a request.
pub(super) fn source(dm: &sentez_dom::DataModel, id: InstanceId) -> Option<Cow<'_, str>> {
    let instance = dm.instance(id)?;
    if let Some(Variant::String(code)) = instance.props.get(n::Source) {
        return Some(Cow::Borrowed(code));
    }
    match dm.db().default_value(&instance.class, n::Source)? {
        Variant::String(code) => Some(Cow::Owned(code)),
        _ => None,
    }
}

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
    let methods = &*METHODS;
    let classes: Vec<_> = db.classes().map(|c| &c.name).collect();
    let services: Vec<_> = classes.iter().filter(|name| db.is_service(name)).collect();
    let api = json!({"classes":classes,"services":services,"implementedMethods":methods,
        "operationLimit":config::assistant().operation_limit});
    format!(
        "{}\n{api}",
        include_str!("../../../../../docs/ASSISTANT.md")
            .split("<!-- studio-only -->")
            .next()
            .unwrap_or_default()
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
    let (nodes, mut truncated) = nodes(dm);
    let m = config::assistant();
    let mut left = m.tree_bytes;
    let mut rows = Vec::new();
    for (object, parent) in nodes {
        let name: String = dm.name(object).chars().take(m.name_limit).collect();
        let row = json!([parent, name, dm.class(object)]);
        let Some(rest) = left.checked_sub(row.to_string().len() + 1) else {
            truncated = true;
            break;
        };
        left = rest;
        rows.push(row);
    }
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
    let limits = config::assistant();
    let mut schema = BTreeMap::new();
    let mut schema_left = limits.schema_bytes;
    let mut seen = HashSet::new();
    let selection: Vec<_> = snapshot
        .selection
        .iter()
        .enumerate()
        .map(|(index, &id)| {
            let class = dm.class(id).unwrap_or_default();
            if seen.insert(class) {
                let props = fields(dm.db(), class);
                if let Some(rest) = schema_left.checked_sub(json!(props).to_string().len()) {
                    schema_left = rest;
                    schema.insert(class, props);
                }
            }
            let mut item = json!({"index":index,"class":class});
            let path = dm.full_name(id);
            if path.len() <= limits.log_chars {
                item["path"] = Value::String(path);
            } else {
                item["name"] = Value::String(dm.name(id).chars().take(limits.name_limit).collect());
                item["pathOmitted"] = json!(true);
            }
            for name in [n::Position, n::Size] {
                if let Some(Variant::Vector3(v)) = dm.property(id, name) {
                    item[name] = json!([v.x, v.y, v.z]);
                }
            }
            if snapshot.source {
                if let Some(code) = source(&dm, id) {
                    if snapshot.includes_source(id) {
                        if let Some(issue) = sentez_luau::check_syntax(&code) {
                            item["syntaxError"] =
                                json!({"line":issue.line,"message":issue.message});
                        }
                        item[n::Source] = Value::String(code.into_owned());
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
    let mut left = limits.history_bytes;
    let mut start = turns.len();
    for (user, reply) in turns.iter().rev().take(limits.history_limit) {
        let Some(rest) = left.checked_sub(user.len() + reply.len()) else {
            break;
        };
        left = rest;
        start -= 1;
    }
    for (user, reply) in &turns[start..] {
        messages.push(json!({"role":"user","content":user}));
        messages.push(json!({"role":"assistant","content":reply}));
    }
    let mut data = json!({"mode":mode,"selection":selection,"properties":schema,"request":prompt});
    if start > 0 {
        data["historyOmitted"] = json!(start);
    }
    if s.selection.len() > selection.len() {
        data["selectionTruncated"] = json!(true);
    }
    if let Some(outline) = &history.outline {
        data["activePlan"] = json!(outline);
    }
    data["maxCalls"] = json!(limits.tool_limit + if agent { limits.step_limit } else { 1 });
    data["hierarchy"] = hierarchy(&dm);
    data["diagnostics"] = s.log.with_lines(|lines| {
        let mut recent = Vec::new();
        let mut unique = HashSet::new();
        let mut left = limits.diagnostic_bytes;
        for line in lines.iter().rev().take(limits.tree_limit) {
            if !matches!(
                line.kind,
                sentez_luau::LogKind::Error | sentez_luau::LogKind::Warning
            ) {
                continue;
            }
            let text: String = line.text.chars().take(limits.log_chars).collect();
            let kind = format!("{:?}", line.kind);
            if !unique.insert((kind.clone(), text.clone())) {
                continue;
            }
            let Some(rest) = left.checked_sub(text.len()) else {
                break;
            };
            left = rest;
            recent.push(json!({"kind":kind,"text":text}));
            if recent.len() == limits.log_limit {
                break;
            }
        }
        Value::Array(recent)
    });
    messages.push(json!({"role":"user","content":data.to_string()}));
    messages
}
pub(super) fn api(classes: &[String], filter: &[String]) -> Value {
    let db = sentez_reflection::embedded();
    let mut result = BTreeMap::<&String, Value>::new();
    let mut remaining = config::assistant().api_bytes;
    let wanted: HashSet<_> = filter.iter().map(String::as_str).collect();
    for class in classes.iter().take(config::assistant().tool_classes) {
        if class.len() > config::assistant().name_limit || result.contains_key(class) {
            continue;
        }
        if db.class(class).is_none() {
            result.insert(class, Value::Null);
            continue;
        }
        let mut members = BTreeMap::<&String, Value>::new();
        let mut truncated = false;
        for parent in db.ancestry(class) {
            for member in parent.members.iter().filter(|m| m.is_scriptable()) {
                if (!wanted.is_empty() && !wanted.contains(member.name.as_str()))
                    || members.contains_key(&member.name)
                {
                    continue;
                }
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
                if let Some(rest) =
                    remaining.checked_sub(member.name.len() + info.to_string().len())
                {
                    members.insert(&member.name, info);
                    remaining = rest;
                } else {
                    truncated = true;
                }
            }
        }
        let parent = config::insertables()
            .iter()
            .find(|i| i.class == *class)
            .map(|i| &i.parent);
        result.insert(class,json!({"truncated":truncated,"suggestedParent":parent,"ancestry":db.ancestry(class).map(|c|&c.name).collect::<Vec<_>>(),"creatable":db.is_creatable(class),"service":db.is_service(class),"members":members}));
    }
    json!(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::assistant::{History, Plan};

    #[test]
    fn selection_budget_omits_whole_scripts_and_blocks_unseen_edits() {
        let mut s = EditorSession::new();
        let mut ids = Vec::new();
        let script = format!("--{}", "a".repeat(config::assistant().source_limit - 2));
        for _ in 0..2 {
            s.clear_selection();
            s.insert(n::Script);
            let id = s.primary().unwrap();
            s.dm.borrow_mut()
                .set_property(id, n::Source, Variant::String(script.clone()))
                .unwrap();
            ids.push(id);
        }
        s.selection = ids;
        let snapshot = Snapshot::new(&s, true);
        let request = messages(&s, &snapshot, true, &History::default(), "review");
        let data: Value =
            serde_json::from_str(request.last().unwrap()["content"].as_str().unwrap()).unwrap();
        assert_eq!(data["selection"][0][n::Source], script);
        assert_eq!(data["selection"][1]["sourceOmitted"], true);
        assert!(data["selection"][1].get(n::Source).is_none());
        let edit = Plan::parse(r#"{"message":"edit","operations":[{"op":"set","target":1,"properties":{"Source":"print(1)"}}]}"#).unwrap();
        assert!(snapshot.preview(&s, &edit).is_err());
    }

    #[test]
    fn bounded_tree_keeps_search_indices_and_omits_old_turns() {
        let s = EditorSession::new();
        {
            let mut dm = s.dm.borrow_mut();
            let parent = dm.get_service(n::Workspace).unwrap();
            for i in 0..config::assistant().tree_limit {
                let id = dm.create(n::Model).unwrap();
                dm.set_property(
                    id,
                    n::Name,
                    Variant::String(format!("{}-{i}", "x".repeat(110))),
                )
                .unwrap();
                dm.set_parent(id, Some(parent)).unwrap();
            }
        }
        let mut history = History::default();
        history
            .turns
            .push(("old".into(), "x".repeat(config::assistant().history_bytes)));
        history.turns.push(("recent".into(), "ok".into()));
        let request = messages(&s, &Snapshot::new(&s, true), true, &history, "review");
        assert_eq!(request.len(), 4);
        assert_eq!(request[1]["content"], "recent");
        assert!(!request[0]["content"]
            .as_str()
            .unwrap()
            .contains("Studio setup and data handling"));
        let data: Value =
            serde_json::from_str(request.last().unwrap()["content"].as_str().unwrap()).unwrap();
        let rows = data["hierarchy"]["nodes"].as_array().unwrap();
        assert_eq!(data["hierarchy"]["truncated"], true);
        assert!(rows.len() < config::assistant().tree_limit);
        let dm = s.dm.borrow();
        for (i, row) in rows.iter().enumerate() {
            let id = crate::panels::assistant::search::at(&dm, i).unwrap();
            assert_eq!(row[1], dm.name(id));
        }
        assert_eq!(history.turns.len(), 2);
    }
}

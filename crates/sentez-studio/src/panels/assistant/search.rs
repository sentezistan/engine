//! Walk the same breadth-first order as the initial snapshot, including its omitted tail.
use crate::config;
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId, Variant};
use serde_json::{json, Value};
use std::collections::VecDeque;

fn walk(dm: &DataModel) -> impl Iterator<Item = InstanceId> + '_ {
    let mut queue = VecDeque::from([dm.root()]);
    std::iter::from_fn(move || {
        let id = queue.pop_front()?;
        queue.extend(dm.children(id).iter().copied());
        Some(id)
    })
}

pub(super) fn at(dm: &DataModel, index: usize) -> Option<InstanceId> {
    walk(dm).nth(index)
}
pub(super) fn find(dm: &DataModel, query: &str, scripts: bool) -> Value {
    let m = config::assistant();
    let needle = query.trim().to_lowercase();
    if needle.is_empty() || needle.len() > m.name_limit {
        return json!({"error":config::ui_text().assistant.bad_tool});
    }
    let mut matches = Vec::new();
    let mut remaining = m.search_budget;
    let mut truncated = false;
    for (index, id) in walk(dm).enumerate() {
        if matches.len() >= m.selection_limit || remaining == 0 {
            truncated = true;
            break;
        }
        let class = dm.class(id).unwrap_or_default();
        let name = dm.name(id);
        if scripts {
            if dm.db().property_type(class, n::Source).is_none() {
                continue;
            }
            let Some(Variant::String(source)) = dm.property(id, n::Source) else {
                continue;
            };
            for (line, text) in source.lines().enumerate() {
                if text.len() >= remaining || matches.len() >= m.selection_limit {
                    truncated = true;
                    remaining = 0;
                    break;
                }
                remaining -= text.len() + 1;
                if text.to_lowercase().contains(&needle) {
                    let snippet: String = text.chars().take(m.log_chars).collect();
                    matches.push(json!({"index":index,"name":name.chars().take(m.name_limit).collect::<String>(),"line":line+1,"snippet":snippet}));
                }
            }
        } else if name.to_lowercase().contains(&needle) || class.to_lowercase().contains(&needle) {
            let path: String = dm.full_name(id).chars().take(m.log_chars).collect();
            matches.push(json!({"index":index,"path":path,"class":class}));
        }
    }
    json!({"matches":matches,"truncated":truncated})
}

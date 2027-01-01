use super::{fire, has_listeners};
use crate::instance::instance_to_lua;
use crate::shared::Shared;
use mlua::{Lua, MultiValue, Value};
use sentez_dom::DomEvent;
use sentez_types::{names as n, InstanceId};
use std::collections::HashSet;
use std::rc::Rc;

/// Translates queued `DomEvent`s into script-visible signals. Loops because handlers may
/// themselves change the tree; the cap protects against runaway feedback.
pub fn pump_dom_events(lua: &Lua, shared: &Rc<Shared>) {
    // Mutations inside handlers belong to the next round of this same pump.
    if shared.signals.borrow().pumping {
        return;
    }
    shared.signals.borrow_mut().pumping = true;
    drain(lua, shared);
    shared.signals.borrow_mut().pumping = false;
}

fn drain(lua: &Lua, shared: &Rc<Shared>) {
    for _ in 0..shared.meter.budget().signal_rounds {
        let events = shared.dm.borrow_mut().drain_events();
        if events.is_empty() {
            return;
        }
        let mut destroyed = HashSet::new();
        for ev in events {
            if !shared.collections.borrow().is_empty() {
                if let Err(e) = crate::api::collection_service::update(lua, shared, &ev) {
                    shared.report_bridge(crate::Bridge::Events, &format!("{ev:?}"), &e);
                }
            }
            if let DomEvent::PropertyChanged { id, .. } = &ev {
                if !shared.signals.borrow().handlers.contains_key(id) {
                    continue;
                }
            }
            if let Err(e) = dispatch(lua, shared, &ev, &mut destroyed) {
                shared.report_bridge(crate::Bridge::Events, &format!("{ev:?}"), &e);
            }
        }
        // After the batch, so a script still hears the `Destroying` of its ancestors.
        if !destroyed.is_empty() {
            shared.signals.borrow_mut().forget_scripts(&destroyed);
            shared.scheduler.borrow_mut().forget_scripts(&destroyed);
            shared.render_steps.borrow_mut().forget_scripts(&destroyed);
        }
    }
}

fn dispatch(
    lua: &Lua,
    shared: &Rc<Shared>,
    event: &DomEvent,
    destroyed: &mut HashSet<InstanceId>,
) -> mlua::Result<()> {
    let inst = |id: InstanceId| instance_to_lua(lua, shared, id);
    let one = |v: Value| MultiValue::from_iter([v]);
    match *event {
        DomEvent::DetachedTagChanged { .. } => {}
        DomEvent::TeamChanged { player, old, new } => {
            for (team, name) in [(old, n::PlayerRemoved), (new, n::PlayerAdded)] {
                if let Some(owner) = team.filter(|&id| has_listeners(shared, id, name)) {
                    fire(lua, shared, owner, name, one(inst(player)?));
                }
            }
        }
        DomEvent::ChildAdded {
            parent,
            child,
            ref ancestors,
            ref subtree,
        } => {
            if has_listeners(shared, parent, n::ChildAdded) {
                fire(lua, shared, parent, n::ChildAdded, one(inst(child)?));
            }
            for &a in ancestors {
                if has_listeners(shared, a, n::DescendantAdded) {
                    for &d in subtree.iter() {
                        fire(lua, shared, a, n::DescendantAdded, one(inst(d)?));
                    }
                }
            }
        }
        DomEvent::ChildRemoved {
            parent,
            child,
            ref ancestors,
            ref subtree,
        } => {
            if has_listeners(shared, parent, n::ChildRemoved) {
                fire(lua, shared, parent, n::ChildRemoved, one(inst(child)?));
            }
            for &a in ancestors {
                if has_listeners(shared, a, n::DescendantRemoving) {
                    for &d in subtree.iter() {
                        fire(lua, shared, a, n::DescendantRemoving, one(inst(d)?));
                    }
                }
            }
        }
        DomEvent::AncestryChanged {
            id,
            new_parent,
            ref subtree,
        } => {
            for &d in subtree.iter() {
                if has_listeners(shared, d, n::AncestryChanged) {
                    let p = match new_parent {
                        Some(p) => inst(p)?,
                        None => Value::Nil,
                    };
                    let args = MultiValue::from_iter([inst(id)?, p]);
                    fire(lua, shared, d, n::AncestryChanged, args);
                }
            }
        }
        DomEvent::PropertyChanged { id, ref name } => {
            if has_listeners(shared, id, n::Changed) {
                fire(
                    lua,
                    shared,
                    id,
                    n::Changed,
                    one(Value::String(lua.create_string(name)?)),
                );
            }
            let key = format!("PropertyChanged:{name}");
            if has_listeners(shared, id, &key) {
                fire(lua, shared, id, &key, MultiValue::new());
            }
        }
        DomEvent::AttributeChanged { id, ref name } => {
            if has_listeners(shared, id, n::AttributeChanged) {
                fire(
                    lua,
                    shared,
                    id,
                    n::AttributeChanged,
                    one(Value::String(lua.create_string(name)?)),
                );
            }
            let key = format!("AttributeChanged:{name}");
            if has_listeners(shared, id, &key) {
                fire(lua, shared, id, &key, MultiValue::new());
            }
        }
        DomEvent::TagChanged {
            id,
            ref tag,
            present,
        } => {
            crate::api::collection_service::membership_changed(lua, shared, id, tag, present)?;
        }
        DomEvent::Destroying { id } => {
            if shared.active_scene.get() == Some(id) {
                shared.active_scene.set(None);
            }
            shared.modules.borrow_mut().remove(&id);
            shared.network_owners.borrow_mut().remove(&id);
            if has_listeners(shared, id, n::Destroying) {
                fire(lua, shared, id, n::Destroying, MultiValue::new());
            }
            shared.signals.borrow_mut().forget_owner(id);
            destroyed.insert(id);
            crate::gameplay::humanoid::forget(lua, id);
        }
    }

    Ok(())
}

//! `Instance` class members. https://create.roblox.com/docs/reference/engine/classes/Instance

use super::arguments::string;
use super::{ret, Registry};
use crate::convert::{lua_to_variant, variant_to_lua};
use crate::instance::{instance_to_lua, locked_error, parent_locked, InstanceRef};
use mlua::{FromLuaMulti, Lua, MultiValue, Value};
use sentez_types::{InstanceId, Variant};

type R = mlua::Result<MultiValue>;

fn opt_inst(lua: &Lua, this: &InstanceRef, id: Option<InstanceId>) -> mlua::Result<Value> {
    match id {
        Some(i) => instance_to_lua(lua, &this.shared, i),
        None => Ok(Value::Nil),
    }
}

pub(super) fn inst_list(
    lua: &Lua,
    this: &InstanceRef,
    ids: Vec<InstanceId>,
) -> mlua::Result<Value> {
    let t = lua.create_table()?;
    for (i, id) in ids.into_iter().enumerate() {
        t.raw_set(i + 1, instance_to_lua(lua, &this.shared, id)?)?;
    }
    Ok(Value::Table(t))
}

fn destroy(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let mut dm = this.shared.dm.borrow_mut();
    if parent_locked(&dm, this.id) {
        return Err(locked_error(&dm, this.id));
    }
    dm.destroy(this.id);
    drop(dm);
    ret(lua, ())
}

fn clear_all_children(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let kids: Vec<_> = this.shared.dm.borrow().children(this.id).to_vec();
    let mut dm = this.shared.dm.borrow_mut();
    for k in kids {
        if !parent_locked(&dm, k) {
            dm.destroy(k);
        }
    }
    drop(dm);
    ret(lua, ())
}

fn clone(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let id = this.shared.dm.borrow_mut().clone_instance(this.id);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (name, rec): (String, Option<bool>) = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_child(this.id, &name, rec.unwrap_or(false));
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child_of_class(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_child_of_class(this.id, &class);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_child_which_is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (class, rec): (String, Option<bool>) = FromLuaMulti::from_lua_multi(args, lua)?;
    let id =
        this.shared
            .dm
            .borrow()
            .find_first_child_which_is_a(this.id, &class, rec.unwrap_or(false));
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this.shared.dm.borrow().find_first_ancestor(this.id, &name);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor_which_is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = this
        .shared
        .dm
        .borrow()
        .find_first_ancestor_which_is_a(this.id, &class);
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn find_first_ancestor_of_class(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let id = {
        let dm = this.shared.dm.borrow();
        let mut cur = dm.parent(this.id);
        loop {
            match cur {
                Some(p) if dm.class(p) == Some(class.as_str()) => break Some(p),
                Some(p) => cur = dm.parent(p),
                None => break None,
            }
        }
    };
    let v = opt_inst(lua, this, id)?;
    ret(lua, v)
}

fn get_children(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids = this.shared.dm.borrow().children(this.id).to_vec();
    let v = inst_list(lua, this, ids)?;
    ret(lua, v)
}

fn get_descendants(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ids = this.shared.dm.borrow().descendants(this.id);
    let v = inst_list(lua, this, ids)?;
    ret(lua, v)
}

fn is_a(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let class: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let r = this.shared.dm.borrow().is_a(this.id, &class);
    ret(lua, r)
}

fn other_id(lua: &Lua, args: MultiValue) -> mlua::Result<InstanceId> {
    let r: mlua::UserDataRef<InstanceRef> = FromLuaMulti::from_lua_multi(args, lua)?;
    Ok(r.id)
}

fn is_descendant_of(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let other = other_id(lua, args)?;
    let r = this.shared.dm.borrow().is_descendant_of(this.id, other);
    ret(lua, r)
}

fn is_ancestor_of(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let other = other_id(lua, args)?;
    let r = this.shared.dm.borrow().is_ancestor_of(this.id, other);
    ret(lua, r)
}

fn get_full_name(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let n = this.shared.dm.borrow().full_name(this.id);
    ret(lua, n)
}

#[derive(serde::Deserialize)]
struct AttributeRules {
    max_name_length: usize,
    punctuation: String,
    reserved_prefix: String,
}

fn check_attribute_name(name: &str) -> mlua::Result<()> {
    static RULES: std::sync::LazyLock<AttributeRules> = std::sync::LazyLock::new(|| {
        toml::from_str(include_str!(
            "../../../../data/config/engine/attributes.toml"
        ))
        .expect("embedded attributes.toml is valid")
    });
    let allowed = |c: char| c.is_ascii_alphanumeric() || RULES.punctuation.contains(c);
    let valid = !name.is_empty()
        && name.len() <= RULES.max_name_length
        && !name.starts_with(&RULES.reserved_prefix)
        && name.chars().all(allowed);
    if valid {
        Ok(())
    } else {
        Err(mlua::Error::runtime(sentez_types::text::fill(
            "luau_instance.attribute_name_not_allowed",
            &[&name],
        )))
    }
}

/// Only value types: references and tables cannot be saved with the place.
fn attribute_value(value: &Value) -> mlua::Result<Variant> {
    match lua_to_variant(value, None) {
        Ok(
            v @ (Variant::Bool(_)
            | Variant::Int(_)
            | Variant::Float(_)
            | Variant::String(_)
            | Variant::Vector2(_)
            | Variant::Vector3(_)
            | Variant::CFrame(_)
            | Variant::Color3(_)
            | Variant::UDim(_)
            | Variant::UDim2(_)
            | Variant::Enum(_)),
        ) => Ok(v),
        _ => Err(mlua::Error::runtime(sentez_types::text::fill(
            "luau_instance.attribute_type_not_supported",
            &[&value.type_name()],
        ))),
    }
}

fn set_attribute(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let (name, value): (String, Value) = FromLuaMulti::from_lua_multi(args, lua)?;
    check_attribute_name(&name)?;
    let v = match value {
        Value::Nil => None,
        other => Some(attribute_value(&other)?),
    };
    this.shared.dm.borrow_mut().set_attribute(this.id, &name, v);
    ret(lua, ())
}

fn get_attribute(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let v = this.shared.dm.borrow().attribute(this.id, &name).cloned();
    match v {
        Some(v) => {
            let l = variant_to_lua(lua, &this.shared, &v)?;
            ret(lua, l)
        }
        None => ret(lua, Value::Nil),
    }
}

fn get_attributes(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let attrs: Vec<(String, Variant)> = {
        let dm = this.shared.dm.borrow();
        dm.instance(this.id)
            .map(|i| {
                i.attributes
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default()
    };
    let t = lua.create_table()?;
    for (k, v) in attrs {
        t.set(k, variant_to_lua(lua, &this.shared, &v)?)?;
    }
    ret(lua, t)
}

pub(super) fn signal(lua: &Lua, this: &InstanceRef, name: String) -> R {
    let s = crate::signals::LSignal {
        shared: this.shared.clone(),
        owner: this.id,
        name,
    };
    ret(lua, lua.create_userdata(s)?)
}

fn get_property_changed_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let prop: String = FromLuaMulti::from_lua_multi(args, lua)?;
    signal(lua, this, format!("PropertyChanged:{prop}"))
}

fn get_attribute_changed_signal(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let attr: String = FromLuaMulti::from_lua_multi(args, lua)?;
    signal(lua, this, format!("AttributeChanged:{attr}"))
}

pub(super) fn add_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().add_tag(this.id, &tag);
    ret(lua, ())
}

pub(super) fn remove_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    this.shared.dm.borrow_mut().remove_tag(this.id, &tag);
    ret(lua, ())
}

pub(super) fn has_tag(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let tag: String = FromLuaMulti::from_lua_multi(args, lua)?;
    let r = this.shared.dm.borrow().has_tag(this.id, &tag);
    ret(lua, r)
}

pub(super) fn get_tags(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let tags: Vec<String> = this
        .shared
        .dm
        .borrow()
        .instance(this.id)
        .map(|i| i.tags.iter().cloned().collect())
        .unwrap_or_default();
    ret(lua, tags)
}

fn find_first_descendant(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "FindFirstDescendant")?;
    let found = {
        let dm = this.shared.dm.borrow();
        dm.descendants(this.id)
            .into_iter()
            .find(|d| dm.name(*d) == name.as_str())
    };
    match found {
        Some(id) => ret(lua, instance_to_lua(lua, &this.shared, id)?),
        None => ret(lua, Value::Nil),
    }
}

fn get_debug_id(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, format!("SN{:X}", this.id.0))
}

fn get_actor(lua: &Lua, _: &InstanceRef, _: MultiValue) -> R {
    ret(lua, Value::Nil)
}

fn class_of(this: &InstanceRef) -> mlua::Result<String> {
    this.shared
        .dm
        .borrow()
        .class(this.id)
        .map(str::to_owned)
        .ok_or_else(|| {
            mlua::Error::runtime(sentez_types::text::get(
                "luau_instance_extra.the_instance_has_been",
            ))
        })
}

fn is_property_modified(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "IsPropertyModified")?;
    let class = class_of(this)?;
    let default = this
        .shared
        .db
        .default_value(&class, &name)
        .ok_or_else(|| mlua::Error::runtime(format!("{name} is not a valid property name.")))?;
    let now = this.shared.dm.borrow().property(this.id, &name);
    ret(lua, now.is_some_and(|v| v != default))
}

fn reset_property(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "ResetPropertyToDefault")?;
    let class = class_of(this)?;
    let default = this
        .shared
        .db
        .default_value(&class, &name)
        .ok_or_else(|| mlua::Error::runtime(format!("{name} is not a valid property name.")))?;
    this.shared
        .dm
        .borrow_mut()
        .set_property(this.id, &name, default)
        .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    ret(lua, ())
}

fn query_descendants(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let source = string(&args, 0, "QueryDescendants")?;
    let ids = if source.is_empty() {
        Vec::new()
    } else {
        super::selector::Selector::parse(&source)?.select(&this.shared.dm.borrow(), this.id)
    };
    ret(lua, inst_list(lua, this, ids)?)
}

pub fn register(r: &mut Registry) {
    r.method(
        sentez_types::names::Instance,
        "QueryDescendants",
        query_descendants,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstDescendant",
        find_first_descendant,
    );
    r.method(sentez_types::names::Instance, "GetDebugId", get_debug_id);
    r.method(sentez_types::names::Instance, "GetActor", get_actor);
    r.method(
        sentez_types::names::Instance,
        "IsPropertyModified",
        is_property_modified,
    );
    r.method(
        sentez_types::names::Instance,
        "ResetPropertyToDefault",
        reset_property,
    );
    r.method(sentez_types::names::Instance, "Destroy", destroy);
    r.method(sentez_types::names::Instance, "Remove", destroy);
    r.method(
        sentez_types::names::Instance,
        "ClearAllChildren",
        clear_all_children,
    );
    r.method(sentez_types::names::Instance, "Clone", clone);
    r.method(
        sentez_types::names::Instance,
        "FindFirstChild",
        find_first_child,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstChildOfClass",
        find_first_child_of_class,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstChildWhichIsA",
        find_first_child_which_is_a,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestor",
        find_first_ancestor,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestorOfClass",
        find_first_ancestor_of_class,
    );
    r.method(
        sentez_types::names::Instance,
        "FindFirstAncestorWhichIsA",
        find_first_ancestor_which_is_a,
    );
    r.method(sentez_types::names::Instance, "GetChildren", get_children);
    r.method(
        sentez_types::names::Instance,
        "GetDescendants",
        get_descendants,
    );
    r.method(sentez_types::names::Instance, "IsA", is_a);
    r.method(
        sentez_types::names::Instance,
        "IsDescendantOf",
        is_descendant_of,
    );
    r.method(
        sentez_types::names::Instance,
        "IsAncestorOf",
        is_ancestor_of,
    );
    r.method(sentez_types::names::Instance, "GetFullName", get_full_name);
    r.method(sentez_types::names::Instance, "SetAttribute", set_attribute);
    r.method(sentez_types::names::Instance, "GetAttribute", get_attribute);
    r.method(
        sentez_types::names::Instance,
        "GetAttributes",
        get_attributes,
    );
    r.method(
        sentez_types::names::Instance,
        "GetPropertyChangedSignal",
        get_property_changed_signal,
    );
    r.method(
        sentez_types::names::Instance,
        "GetAttributeChangedSignal",
        get_attribute_changed_signal,
    );
    r.method(sentez_types::names::Instance, "AddTag", add_tag);
    r.method(sentez_types::names::Instance, "RemoveTag", remove_tag);
    r.method(sentez_types::names::Instance, "HasTag", has_tag);
    r.method(sentez_types::names::Instance, "GetTags", get_tags);
}

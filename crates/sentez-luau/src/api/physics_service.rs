//! Collision groups, exposed on `PhysicsService` and `WorldRoot`.

use super::arguments::*;
use super::{ret, Registry};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
type R = mlua::Result<MultiValue>;

fn group_err(e: String) -> mlua::Error {
    mlua::Error::runtime(e)
}

fn register_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "RegisterCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .register(&name)
        .map_err(group_err)?;
    ret(lua, ())
}

fn unregister_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "UnregisterCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .unregister(&name)
        .map_err(group_err)?;
    ret(lua, ())
}

fn rename_group(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let from = string(&args, 0, "RenameCollisionGroup")?;
    let to = string(&args, 1, "RenameCollisionGroup")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .rename(&from, &to)
        .map_err(group_err)?;
    let mut dm = this.shared.dm.borrow_mut();
    let property = sentez_types::names::CollisionGroup;
    let mut members: Vec<_> = dm
        .instances()
        .filter(|i| i.props.get(property).and_then(|v| v.as_str()) == Some(from.as_str()))
        .filter(|i| dm.is_a(i.id, sentez_types::names::BasePart))
        .map(|i| i.id)
        .collect();
    members.sort_unstable();
    for id in members {
        dm.set_property(id, property, sentez_types::Variant::String(to.clone()))
            .map_err(|e| group_err(e.to_string()))?;
    }
    drop(dm);
    ret(lua, ())
}

fn set_collidable(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let a = string(&args, 0, "CollisionGroupSetCollidable")?;
    let b = string(&args, 1, "CollisionGroupSetCollidable")?;
    let on = boolean(&args, 2, "CollisionGroupSetCollidable")?;
    this.shared
        .physics
        .borrow_mut()
        .groups
        .set_collidable(&a, &b, on)
        .map_err(group_err)?;
    ret(lua, ())
}

fn are_collidable(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let a = string(&args, 0, "CollisionGroupsAreCollidable")?;
    let b = string(&args, 1, "CollisionGroupsAreCollidable")?;
    let ph = this.shared.physics.borrow();
    let (Some(ia), Some(ib)) = (ph.groups.id_of(&a), ph.groups.id_of(&b)) else {
        let bad = if ph.groups.id_of(&a).is_none() { a } else { b };
        return Err(group_err(format!(
            "{bad} is not a valid collision group name."
        )));
    };
    ret(lua, ph.groups.collidable(ia, ib))
}

fn is_registered(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    let name = string(&args, 0, "IsCollisionGroupRegistered")?;
    ret(
        lua,
        this.shared.physics.borrow().groups.id_of(&name).is_some(),
    )
}

fn registered_groups(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let ph = this.shared.physics.borrow();
    let out = lua.create_table()?;
    for (n, (id, name)) in ph.groups.registered().enumerate() {
        let t = lua.create_table()?;
        t.set("name", name)?;
        t.set("id", id)?;
        t.set("mask", ph.groups.filter_mask(id))?;
        out.raw_set(n + 1, t)?;
    }
    ret(lua, out)
}

fn max_groups(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    ret(lua, this.shared.physics.borrow().groups.limit() as i64)
}

pub fn register(r: &mut Registry) {
    for class in [
        sentez_types::names::WorldRoot,
        sentez_types::names::PhysicsService,
    ] {
        r.method(class, "RegisterCollisionGroup", register_group);
        r.method(class, "UnregisterCollisionGroup", unregister_group);
        r.method(class, "RenameCollisionGroup", rename_group);
        r.method(class, "CollisionGroupSetCollidable", set_collidable);
        r.method(class, "CollisionGroupsAreCollidable", are_collidable);
        r.method(class, "IsCollisionGroupRegistered", is_registered);
        r.method(class, "GetRegisteredCollisionGroups", registered_groups);
        r.method(class, "GetMaxCollisionGroups", max_groups);
    }
}

//! `PVInstance:GetPivot` / `PivotTo` for parts and models.

use super::arguments::cframe;
use super::{ret, Registry};
use crate::datatypes::LCFrame;
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
use sentez_dom::DataModel;
use sentez_types::{CFrame, InstanceId, Variant};

type R = mlua::Result<MultiValue>;

fn cf_prop(dm: &DataModel, id: InstanceId, name: &str) -> CFrame {
    dm.property(id, name)
        .and_then(|v| v.as_cframe())
        .unwrap_or_default()
}

pub(crate) fn pivot_of(dm: &DataModel, id: InstanceId) -> CFrame {
    if dm.is_a(id, sentez_types::names::BasePart) {
        return cf_prop(dm, id, sentez_types::names::CFrame).mul_cframe(cf_prop(
            dm,
            id,
            sentez_types::names::PivotOffset,
        ));
    }
    if let Some(Variant::Ref(Some(primary))) = dm.property(id, sentez_types::names::PrimaryPart) {
        if dm.exists(primary) {
            return pivot_of(dm, primary);
        }
    }
    if assigned_pivot(dm, id) {
        return cf_prop(dm, id, sentez_types::names::WorldPivot);
    }
    // A model nobody has pivoted yet turns about the middle of what it holds.
    super::model::bounds(dm, id).map_or_else(CFrame::default, |(centre, _)| centre)
}

fn assigned_pivot(dm: &DataModel, id: InstanceId) -> bool {
    dm.instance(id)
        .is_some_and(|i| i.props.contains_key(sentez_types::names::WorldPivot))
}

/// Moves the stored pivots of `models` along with the parts they describe.
pub(super) fn carry_pivots(
    dm: &mut DataModel,
    models: impl IntoIterator<Item = InstanceId>,
    moved: impl Fn(CFrame) -> CFrame,
) {
    for id in models {
        if assigned_pivot(dm, id) {
            let pivot = moved(cf_prop(dm, id, sentez_types::names::WorldPivot));
            let _ = dm.set_property(id, sentez_types::names::WorldPivot, Variant::CFrame(pivot));
        }
    }
}

fn get_pivot(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let cf = pivot_of(&this.shared.dm.borrow(), this.id);
    ret(lua, LCFrame(cf))
}

fn pivot_to(lua: &Lua, this: &InstanceRef, args: MultiValue) -> R {
    move_parts(lua, this, cframe(&args, 0, "PivotTo")?, None)
}

pub(super) fn move_parts(
    lua: &Lua,
    this: &InstanceRef,
    target: CFrame,
    primary: Option<(InstanceId, CFrame)>,
) -> R {
    let invalid = || {
        mlua::Error::runtime(sentez_types::text::get(
            "luau_pivot.pivotto_requires_a_finite",
        ))
    };
    let target = target.rigid().ok_or_else(invalid)?;
    let mut dm = this.shared.dm.borrow_mut();
    let origin = primary
        .map_or_else(|| pivot_of(&dm, this.id), |(_, cf)| cf)
        .rigid()
        .ok_or_else(invalid)?;
    let delta = target.rotation * origin.rotation.transpose();
    let mut parts = Vec::new();
    if dm.is_a(this.id, sentez_types::names::BasePart) {
        parts.push(this.id);
    }
    parts.extend(
        dm.descendants(this.id)
            .into_iter()
            .filter(|i| dm.is_a(*i, sentez_types::names::BasePart)),
    );
    let follow = |old: CFrame| CFrame {
        position: target.position
            + sentez_types::Vector3::from_glam(delta * (old.position - origin.position).to_glam()),
        rotation: delta * old.rotation,
    };
    let moves = parts
        .into_iter()
        .map(|part| {
            let old = cf_prop(&dm, part, sentez_types::names::CFrame);
            let moved = if old == origin || primary.is_some_and(|(id, _)| id == part) {
                target
            } else {
                follow(old).rigid().ok_or_else(invalid)?
            };
            Ok::<_, mlua::Error>((part, moved))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut models = dm.descendants(this.id);
    if primary.is_some() {
        models.push(this.id);
    }
    carry_pivots(&mut dm, models, follow);
    for (part, moved) in moves {
        dm.set_property(part, sentez_types::names::CFrame, Variant::CFrame(moved))
            .map_err(|e| mlua::Error::runtime(e.to_string()))?;
    }
    if primary.is_none() && dm.is_a(this.id, sentez_types::names::Model) {
        let _ = dm.set_property(
            this.id,
            sentez_types::names::WorldPivot,
            Variant::CFrame(target),
        );
    }
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(sentez_types::names::PVInstance, "GetPivot", get_pivot);
    r.method(sentez_types::names::PVInstance, "PivotTo", pivot_to);
}

//! Teams and Team queries preserve the order in the service hierarchy.
use super::{instance::inst_list, ret, Registry};
use crate::instance::InstanceRef;
use mlua::{Lua, MultiValue};
use sentez_dom::DataModel;
use sentez_types::{names as n, InstanceId, Variant};
use std::collections::HashSet;

type R = mlua::Result<MultiValue>;

fn children<'a>(
    dm: &'a DataModel,
    parent: InstanceId,
    class: &'static str,
) -> impl Iterator<Item = InstanceId> + 'a {
    dm.children(parent)
        .iter()
        .copied()
        .filter(move |&id| dm.class(id) == Some(class))
}

fn get_teams(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let dm = this.shared.dm.borrow();
    let teams = children(&dm, this.id, n::Team).collect();
    ret(lua, inst_list(lua, this, teams)?)
}

fn get_players(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let dm = this.shared.dm.borrow();
    let team = dm.class(this.id) == Some(n::Team);
    let players = dm
        .find_service(n::Players)
        .into_iter()
        .flat_map(|id| children(&dm, id, n::Player))
        .filter(|&p| !team || dm.property(p, n::Team) == Some(Variant::Ref(Some(this.id))))
        .collect();
    ret(lua, inst_list(lua, this, players)?)
}

fn rebalance(lua: &Lua, this: &InstanceRef, _: MultiValue) -> R {
    let mut dm = this.shared.dm.borrow_mut();
    let teams: Vec<_> = children(&dm, this.id, n::Team)
        .filter(|&t| dm.property(t, n::AutoAssignable) == Some(Variant::Bool(true)))
        .collect();
    if teams.is_empty() {
        return ret(lua, ());
    }
    let eligible: HashSet<_> = teams.iter().copied().collect();
    let players: Vec<_> = dm
        .find_service(n::Players)
        .into_iter()
        .flat_map(|id| children(&dm, id, n::Player))
        .filter_map(|p| match dm.property(p, n::Team) {
            Some(Variant::Ref(Some(team))) if eligible.contains(&team) => Some((p, team)),
            _ => None,
        })
        .collect();
    for ((player, old), team) in players.into_iter().zip(teams.into_iter().cycle()) {
        if old != team {
            dm.set_property(player, n::Team, Variant::Ref(Some(team)))
                .map_err(mlua::Error::external)?;
        }
    }
    ret(lua, ())
}

pub fn register(r: &mut Registry) {
    r.method(n::Teams, "GetTeams", get_teams);
    r.method(n::Teams, "RebalanceTeams", rebalance);
    r.method(n::Team, "GetPlayers", get_players);
    r.method(n::Players, "GetPlayers", get_players);
}

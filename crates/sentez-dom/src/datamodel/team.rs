//! Team membership follows the player's color and neutral flag.
use super::*;
use sentez_types::names as n;

impl DataModel {
    /// Pick the least populated eligible team, breaking ties in service order.
    pub fn team_for_join(&self) -> Option<InstanceId> {
        let teams = self.children(self.find_service(n::Teams)?);
        if teams.is_empty() {
            return None;
        }
        let mut counts = HashMap::new();
        for &id in self.children(self.find_service(n::Players)?) {
            if self.class(id) == Some(n::Player)
                && self.property(id, n::Neutral) == Some(Variant::Bool(false))
            {
                if let Some(Variant::Int(color)) = self.property(id, n::TeamColor) {
                    *counts.entry(color).or_insert(0usize) += 1;
                }
            }
        }

        // Team lookup resolves duplicate colors to their first owner.
        let mut seen = HashSet::new();
        teams
            .iter()
            .copied()
            .filter(|&id| self.class(id) == Some(n::Team))
            .filter_map(|id| {
                let Variant::Int(color) = self.property(id, n::TeamColor)? else {
                    return None;
                };
                if !seen.insert(color)
                    || self.property(id, n::AutoAssignable) != Some(Variant::Bool(true))
                {
                    return None;
                }
                Some((id, counts.get(&color).copied().unwrap_or_default()))
            })
            .min_by_key(|&(_, count)| count)
            .map(|(id, _)| id)
    }

    pub(crate) fn player_team(&self, player: InstanceId) -> Option<InstanceId> {
        if self.property(player, n::Neutral)?.as_bool()? {
            return None;
        }
        let color = self.property(player, n::TeamColor)?;
        self.children(self.find_service(n::Teams)?)
            .iter()
            .copied()
            .find(|&id| {
                self.class(id) == Some(n::Team)
                    && self.property(id, n::TeamColor).as_ref() == Some(&color)
            })
    }

    pub(super) fn assign_team(&mut self, player: InstanceId, value: Variant) -> Result<()> {
        match value {
            Variant::Ref(None) | Variant::Nil => {
                self.set_property(player, n::Neutral, Variant::Bool(true))
            }
            Variant::Ref(Some(team)) if self.class(team) == Some(n::Team) => {
                let color = self
                    .property(team, n::TeamColor)
                    .ok_or(DomError::Missing(team))?;
                self.set_property(player, n::TeamColor, color)?;
                self.set_property(player, n::Neutral, Variant::Bool(false))
            }
            other => Err(DomError::TypeMismatch {
                prop: n::Team.into(),
                expected: n::Team.into(),
                got: other.type_name().into(),
            }),
        }
    }

    fn active_team(&self, player: InstanceId) -> Option<InstanceId> {
        if self.class(self.parent(player)?) != Some(n::Players) {
            return None;
        }
        self.player_team(player)
    }

    pub(super) fn team_snapshot(&self, id: InstanceId) -> Vec<(InstanceId, Option<InstanceId>)> {
        match self.class(id) {
            Some(n::Player) => vec![(id, self.active_team(id))],
            Some(n::Team) => self
                .find_service(n::Players)
                .into_iter()
                .flat_map(|players| self.children(players))
                .copied()
                .filter(|&p| self.class(p) == Some(n::Player))
                .map(|p| (p, self.active_team(p)))
                .collect(),
            _ => Vec::new(),
        }
    }

    pub(super) fn notify_teams(&mut self, before: Vec<(InstanceId, Option<InstanceId>)>) {
        for (player, old) in before {
            let new = self.active_team(player);
            if old != new {
                self.events.push(DomEvent::TeamChanged { player, old, new });
                self.events.push(DomEvent::PropertyChanged {
                    id: player,
                    name: n::Team.into(),
                });
            }
        }
    }
}

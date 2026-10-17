use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{BrickColor, InstanceId, PropertyValue};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Team {
    pub instance_id: InstanceId,
    pub name: String,
    pub team_color: BrickColor,
    pub auto_assignable: bool,
    pub players: Vec<i64>,
    pub player_added: RBXScriptSignal<i64>,
    pub player_removed: RBXScriptSignal<i64>,
}

impl Team {
    pub fn new(
        instance_id: InstanceId,
        name: impl Into<String>,
        team_color: BrickColor,
        auto_assignable: bool,
    ) -> Self {
        Self {
            instance_id,
            name: name.into(),
            team_color,
            auto_assignable,
            players: Vec::new(),
            player_added: RBXScriptSignal::new("PlayerAdded"),
            player_removed: RBXScriptSignal::new("PlayerRemoved"),
        }
    }

    pub fn get_players(&self) -> &[i64] {
        &self.players
    }
}

#[derive(Debug, Clone)]
pub struct Teams {
    pub instance_id: InstanceId,
    pub teams: HashMap<InstanceId, Team>,
}

impl Teams {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            teams: HashMap::new(),
        }
    }

    pub fn create_team(
        &mut self,
        tree: &mut InstanceTree,
        name: impl Into<String>,
        team_color: BrickColor,
        auto_assignable: bool,
    ) -> InstanceId {
        let name = name.into();
        let team_id = tree.create_instance("Team", name.clone(), Some(self.instance_id));
        if let Some(inst) = tree.get_mut(team_id) {
            inst.set_property(
                "TeamColor",
                PropertyValue::BrickColor(team_color.clone()),
            );
            inst.set_property("AutoAssignable", PropertyValue::Bool(auto_assignable));
        }
        self.teams.insert(
            team_id,
            Team::new(team_id, name, team_color, auto_assignable),
        );
        team_id
    }

    pub fn get_teams(&self) -> Vec<&Team> {
        let mut list: Vec<&Team> = self.teams.values().collect();
        list.sort_by_key(|t| t.instance_id);
        list
    }

    pub fn assign_player_to_team(&mut self, user_id: i64, team_id: InstanceId) -> bool {
        for team in self.teams.values_mut() {
            if let Some(pos) = team.players.iter().position(|&u| u == user_id) {
                team.players.remove(pos);
                team.player_removed.fire(user_id);
            }
        }
        if let Some(target) = self.teams.get_mut(&team_id) {
            target.players.push(user_id);
            target.player_added.fire(user_id);
            true
        } else {
            false
        }
    }

    pub fn rebalance_teams(&mut self) {
        let mut all_players = Vec::new();
        for team in self.teams.values_mut() {
            all_players.extend(team.players.drain(..));
        }
        let auto_ids: Vec<InstanceId> = self
            .teams
            .values()
            .filter(|t| t.auto_assignable)
            .map(|t| t.instance_id)
            .collect();
        if auto_ids.is_empty() {
            return;
        }
        for (idx, uid) in all_players.into_iter().enumerate() {
            let tid = auto_ids[idx % auto_ids.len()];
            if let Some(team) = self.teams.get_mut(&tid) {
                team.players.push(uid);
                team.player_added.fire(uid);
            }
        }
    }
}

impl RobloxService for Teams {
    fn service_name(&self) -> &'static str {
        "Teams"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, _prop: &str) -> Option<PropertyValue> {
        None
    }

    fn set_service_property(&mut self, _prop: &str, _value: PropertyValue) -> bool {
        false
    }
}

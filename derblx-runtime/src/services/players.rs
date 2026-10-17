use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{BrickColor, InstanceId, PropertyValue, Vector3};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct Player {
    pub instance_id: InstanceId,
    pub user_id: i64,
    pub name: String,
    pub display_name: String,
    pub account_age: u32,
    pub neutral: bool,
    pub team_color: BrickColor,
    pub character: Option<InstanceId>,
    pub backpack: Option<InstanceId>,
    pub player_gui: Option<InstanceId>,
    pub starter_gear: Option<InstanceId>,
    pub leaderstats: Option<InstanceId>,
    pub respawn_location: Option<InstanceId>,
    pub camera_max_zoom_distance: f32,
    pub camera_min_zoom_distance: f32,
    pub health_display_distance: f32,
    pub name_display_distance: f32,
    pub network_ping_seconds: f64,
    pub kicked_reason: Option<String>,
    pub character_added: RBXScriptSignal<InstanceId>,
    pub character_removing: RBXScriptSignal<InstanceId>,
    pub chatted: RBXScriptSignal<String>,
}

impl Player {
    pub fn new(
        instance_id: InstanceId,
        user_id: i64,
        name: impl Into<String>,
        display_name: impl Into<String>,
    ) -> Self {
        let name = name.into();
        let display_name = display_name.into();
        Self {
            instance_id,
            user_id,
            name,
            display_name,
            account_age: 365,
            neutral: true,
            team_color: BrickColor::default(),
            character: None,
            backpack: None,
            player_gui: None,
            starter_gear: None,
            leaderstats: None,
            respawn_location: None,
            camera_max_zoom_distance: 128.0,
            camera_min_zoom_distance: 0.5,
            health_display_distance: 100.0,
            name_display_distance: 100.0,
            network_ping_seconds: 0.035,
            kicked_reason: None,
            character_added: RBXScriptSignal::new("CharacterAdded"),
            character_removing: RBXScriptSignal::new("CharacterRemoving"),
            chatted: RBXScriptSignal::new("Chatted"),
        }
    }

    pub fn load_character(
        &mut self,
        tree: &mut InstanceTree,
        workspace_id: InstanceId,
        spawn_position: Vector3,
    ) -> InstanceId {
        if let Some(old_char) = self.character.take() {
            self.character_removing.fire(old_char);
            tree.destroy(old_char);
        }

        let char_model = tree.create_instance("Model", self.name.clone(), Some(workspace_id));
        let hrp = tree.create_instance("Part", "HumanoidRootPart", Some(char_model));
        if let Some(hrp_inst) = tree.get_mut(hrp) {
            hrp_inst.set_property("Position", PropertyValue::Vector3(spawn_position));
            hrp_inst.set_property("Size", PropertyValue::Vector3(Vector3::new(2.0, 2.0, 1.0)));
        }
        let head = tree.create_instance("Part", "Head", Some(char_model));
        if let Some(head_inst) = tree.get_mut(head) {
            head_inst.set_property(
                "Position",
                PropertyValue::Vector3(spawn_position + Vector3::new(0.0, 1.5, 0.0)),
            );
            head_inst.set_property("Size", PropertyValue::Vector3(Vector3::new(2.0, 1.0, 1.0)));
        }
        let _humanoid = tree.create_instance("Humanoid", "Humanoid", Some(char_model));
        if let Some(model_inst) = tree.get_mut(char_model) {
            model_inst.set_property("PrimaryPart", PropertyValue::InstanceRef(Some(hrp)));
        }

        self.character = Some(char_model);
        self.character_added.fire(char_model);
        char_model
    }

    pub fn distance_from_character(&self, tree: &InstanceTree, point: Vector3) -> f32 {
        let Some(char_id) = self.character else {
            return 0.0;
        };
        let Some(hrp_id) = tree.find_first_child(char_id, "HumanoidRootPart", false) else {
            return 0.0;
        };
        let Some(pos) = tree
            .get(hrp_id)
            .and_then(|i| i.get_property("Position"))
            .and_then(|v| v.as_vector3())
        else {
            return 0.0;
        };
        pos.distance(point)
    }

    pub fn get_network_ping(&self) -> f64 {
        self.network_ping_seconds
    }

    pub fn kick(&mut self, reason: Option<&str>) {
        self.kicked_reason = Some(
            reason
                .unwrap_or("You have been kicked from the experience.")
                .to_string(),
        );
    }

    pub fn chat(&self, message: impl Into<String>) {
        self.chatted.fire(message.into());
    }
}

#[derive(Debug, Clone)]
pub struct Players {
    pub instance_id: InstanceId,
    pub max_players: i32,
    pub preferred_players: i32,
    pub character_auto_loads: bool,
    pub respawn_time: f32,
    pub bubble_chat: bool,
    pub classic_chat: bool,
    pub local_player: Option<i64>,
    players_by_user_id: HashMap<i64, Player>,
    banned_user_ids: HashSet<i64>,
    pub player_added: RBXScriptSignal<i64>,
    pub player_removing: RBXScriptSignal<i64>,
}

impl Players {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            max_players: 50,
            preferred_players: 50,
            character_auto_loads: true,
            respawn_time: 5.0,
            bubble_chat: true,
            classic_chat: true,
            local_player: None,
            players_by_user_id: HashMap::new(),
            banned_user_ids: HashSet::new(),
            player_added: RBXScriptSignal::new("PlayerAdded"),
            player_removing: RBXScriptSignal::new("PlayerRemoving"),
        }
    }

    pub fn add_player(
        &mut self,
        tree: &mut InstanceTree,
        workspace_id: InstanceId,
        user_id: i64,
        name: impl Into<String>,
        display_name: impl Into<String>,
    ) -> Result<InstanceId, String> {
        if self.banned_user_ids.contains(&user_id) {
            return Err(format!("User {} is banned from this server", user_id));
        }
        if self.players_by_user_id.len() as i32 >= self.max_players {
            return Err("Server is full (MaxPlayers reached)".to_string());
        }

        let name = name.into();
        let display_name = display_name.into();
        let player_inst_id = tree.create_instance("Player", name.clone(), Some(self.instance_id));
        let backpack_id = tree.create_instance("Backpack", "Backpack", Some(player_inst_id));
        let player_gui_id = tree.create_instance("PlayerGui", "PlayerGui", Some(player_inst_id));
        let starter_gear_id =
            tree.create_instance("StarterGear", "StarterGear", Some(player_inst_id));

        if let Some(p_inst) = tree.get_mut(player_inst_id) {
            p_inst.set_property("UserId", PropertyValue::Int(user_id));
            p_inst.set_property(
                "DisplayName",
                PropertyValue::String(display_name.clone()),
            );
        }

        let mut player = Player::new(player_inst_id, user_id, name, display_name);
        player.backpack = Some(backpack_id);
        player.player_gui = Some(player_gui_id);
        player.starter_gear = Some(starter_gear_id);

        if self.character_auto_loads {
            player.load_character(tree, workspace_id, Vector3::new(0.0, 5.0, 0.0));
        }

        if self.local_player.is_none() {
            self.local_player = Some(user_id);
        }

        self.players_by_user_id.insert(user_id, player);
        self.player_added.fire(user_id);

        Ok(player_inst_id)
    }

    pub fn remove_player(&mut self, tree: &mut InstanceTree, user_id: i64) -> bool {
        let Some(player) = self.players_by_user_id.remove(&user_id) else {
            return false;
        };
        self.player_removing.fire(user_id);
        if let Some(char_id) = player.character {
            player.character_removing.fire(char_id);
            tree.destroy(char_id);
        }
        tree.destroy(player.instance_id);
        if self.local_player == Some(user_id) {
            self.local_player = self.players_by_user_id.keys().next().copied();
        }
        true
    }

    pub fn get_players(&self) -> Vec<&Player> {
        let mut list: Vec<&Player> = self.players_by_user_id.values().collect();
        list.sort_by_key(|p| p.user_id);
        list
    }

    pub fn get_player_by_user_id(&self, user_id: i64) -> Option<&Player> {
        self.players_by_user_id.get(&user_id)
    }

    pub fn get_player_by_user_id_mut(&mut self, user_id: i64) -> Option<&mut Player> {
        self.players_by_user_id.get_mut(&user_id)
    }

    pub fn get_player_by_name(&self, name: &str) -> Option<&Player> {
        self.players_by_user_id.values().find(|p| p.name == name)
    }

    pub fn get_player_from_character(&self, character_id: InstanceId) -> Option<&Player> {
        self.players_by_user_id
            .values()
            .find(|p| p.character == Some(character_id))
    }

    pub fn get_name_from_user_id_async(&self, user_id: i64) -> String {
        self.players_by_user_id
            .get(&user_id)
            .map(|p| p.name.clone())
            .unwrap_or_else(|| format!("Player_{}", user_id))
    }

    pub fn get_user_id_from_name_async(&self, name: &str) -> Option<i64> {
        self.players_by_user_id
            .values()
            .find(|p| p.name.eq_ignore_ascii_case(name))
            .map(|p| p.user_id)
    }

    pub fn ban_async(&mut self, tree: &mut InstanceTree, user_ids: &[i64], reason: &str) {
        for &uid in user_ids {
            self.banned_user_ids.insert(uid);
            if let Some(p) = self.players_by_user_id.get_mut(&uid) {
                p.kick(Some(reason));
            }
            self.remove_player(tree, uid);
        }
    }

    pub fn unban_async(&mut self, user_ids: &[i64]) {
        for &uid in user_ids {
            self.banned_user_ids.remove(&uid);
        }
    }

    pub fn is_banned(&self, user_id: i64) -> bool {
        self.banned_user_ids.contains(&user_id)
    }
}

impl RobloxService for Players {
    fn service_name(&self) -> &'static str {
        "Players"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "MaxPlayers" => Some(PropertyValue::Int(self.max_players as i64)),
            "PreferredPlayers" => Some(PropertyValue::Int(self.preferred_players as i64)),
            "CharacterAutoLoads" => Some(PropertyValue::Bool(self.character_auto_loads)),
            "RespawnTime" => Some(PropertyValue::Float(self.respawn_time as f64)),
            "BubbleChat" => Some(PropertyValue::Bool(self.bubble_chat)),
            "ClassicChat" => Some(PropertyValue::Bool(self.classic_chat)),
            "NumPlayers" => Some(PropertyValue::Int(self.players_by_user_id.len() as i64)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "MaxPlayers" => {
                if let Some(v) = value.as_i64() {
                    self.max_players = v as i32;
                    return true;
                }
            }
            "PreferredPlayers" => {
                if let Some(v) = value.as_i64() {
                    self.preferred_players = v as i32;
                    return true;
                }
            }
            "CharacterAutoLoads" => {
                if let Some(b) = value.as_bool() {
                    self.character_auto_loads = b;
                    return true;
                }
            }
            "RespawnTime" => {
                if let Some(f) = value.as_f32() {
                    self.respawn_time = f;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

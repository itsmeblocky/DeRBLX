use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{CFrame, CoreGuiType, InstanceId, PropertyValue};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct StarterGui {
    pub instance_id: InstanceId,
    pub reset_player_gui_on_spawn: bool,
    pub show_development_gui: bool,
    pub screen_orientation: String,
    core_gui_enabled: HashMap<CoreGuiType, bool>,
    core_settings: HashMap<String, PropertyValue>,
}

impl StarterGui {
    pub fn new(instance_id: InstanceId) -> Self {
        let mut core_gui_enabled = HashMap::new();
        core_gui_enabled.insert(CoreGuiType::PlayerList, true);
        core_gui_enabled.insert(CoreGuiType::Health, true);
        core_gui_enabled.insert(CoreGuiType::Backpack, true);
        core_gui_enabled.insert(CoreGuiType::Chat, true);
        core_gui_enabled.insert(CoreGuiType::EmotesMenu, true);
        core_gui_enabled.insert(CoreGuiType::SelfView, true);
        core_gui_enabled.insert(CoreGuiType::Captures, true);

        Self {
            instance_id,
            reset_player_gui_on_spawn: true,
            show_development_gui: true,
            screen_orientation: "LandscapeSensor".to_string(),
            core_gui_enabled,
            core_settings: HashMap::new(),
        }
    }

    pub fn set_core_gui_enabled(&mut self, gui_type: CoreGuiType, enabled: bool) {
        if gui_type == CoreGuiType::All {
            for val in self.core_gui_enabled.values_mut() {
                *val = enabled;
            }
        } else {
            self.core_gui_enabled.insert(gui_type, enabled);
        }
    }

    pub fn get_core_gui_enabled(&self, gui_type: CoreGuiType) -> bool {
        if gui_type == CoreGuiType::All {
            self.core_gui_enabled.values().all(|&v| v)
        } else {
            self.core_gui_enabled.get(&gui_type).copied().unwrap_or(true)
        }
    }

    pub fn set_core(&mut self, name: impl Into<String>, value: PropertyValue) {
        self.core_settings.insert(name.into(), value);
    }

    pub fn get_core(&self, name: &str) -> Option<&PropertyValue> {
        self.core_settings.get(name)
    }
}

impl RobloxService for StarterGui {
    fn service_name(&self) -> &'static str {
        "StarterGui"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "ResetPlayerGuiOnSpawn" => Some(PropertyValue::Bool(self.reset_player_gui_on_spawn)),
            "ShowDevelopmentGui" => Some(PropertyValue::Bool(self.show_development_gui)),
            "ScreenOrientation" => Some(PropertyValue::String(self.screen_orientation.clone())),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "ResetPlayerGuiOnSpawn" => {
                if let Some(b) = value.as_bool() {
                    self.reset_player_gui_on_spawn = b;
                    return true;
                }
            }
            "ShowDevelopmentGui" => {
                if let Some(b) = value.as_bool() {
                    self.show_development_gui = b;
                    return true;
                }
            }
            "ScreenOrientation" => {
                if let Some(s) = value.as_str() {
                    self.screen_orientation = s.to_string();
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct ToolData {
    pub instance_id: InstanceId,
    pub name: String,
    pub enabled: bool,
    pub requires_handle: bool,
    pub can_be_dropped: bool,
    pub tool_tip: String,
    pub grip: CFrame,
    pub equipped: bool,
    pub activated: RBXScriptSignal<()>,
    pub equipped_signal: RBXScriptSignal<()>,
    pub unequipped_signal: RBXScriptSignal<()>,
}

impl ToolData {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            enabled: true,
            requires_handle: true,
            can_be_dropped: true,
            tool_tip: String::new(),
            grip: CFrame::IDENTITY,
            equipped: false,
            activated: RBXScriptSignal::new("Activated"),
            equipped_signal: RBXScriptSignal::new("Equipped"),
            unequipped_signal: RBXScriptSignal::new("Unequipped"),
        }
    }

    pub fn activate(&self) {
        if self.enabled {
            self.activated.fire(());
        }
    }

    pub fn equip(&mut self) {
        self.equipped = true;
        self.equipped_signal.fire(());
    }

    pub fn unequip(&mut self) {
        self.equipped = false;
        self.unequipped_signal.fire(());
    }
}

#[derive(Debug, Clone)]
pub struct StarterPack {
    pub instance_id: InstanceId,
    pub tools: HashMap<InstanceId, ToolData>,
}

impl StarterPack {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            tools: HashMap::new(),
        }
    }

    pub fn add_tool(&mut self, tree: &mut InstanceTree, name: impl Into<String>) -> InstanceId {
        let name = name.into();
        let tool_id = tree.create_instance("Tool", name.clone(), Some(self.instance_id));
        self.tools.insert(tool_id, ToolData::new(tool_id, name));
        tool_id
    }

    pub fn clone_into_backpack(
        &self,
        tree: &mut InstanceTree,
        backpack_id: InstanceId,
    ) -> Vec<InstanceId> {
        let mut cloned = Vec::new();
        for &tool_id in self.tools.keys() {
            if let Some(copy_id) = tree.clone_instance(tool_id) {
                tree.set_parent(copy_id, Some(backpack_id));
                cloned.push(copy_id);
            }
        }
        cloned
    }
}

impl RobloxService for StarterPack {
    fn service_name(&self) -> &'static str {
        "StarterPack"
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

#[derive(Debug, Clone)]
pub struct StarterPlayerScripts {
    pub instance_id: InstanceId,
}

impl StarterPlayerScripts {
    pub fn new(instance_id: InstanceId) -> Self {
        Self { instance_id }
    }
}

impl RobloxService for StarterPlayerScripts {
    fn service_name(&self) -> &'static str {
        "StarterPlayerScripts"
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

#[derive(Debug, Clone)]
pub struct StarterCharacterScripts {
    pub instance_id: InstanceId,
}

impl StarterCharacterScripts {
    pub fn new(instance_id: InstanceId) -> Self {
        Self { instance_id }
    }
}

impl RobloxService for StarterCharacterScripts {
    fn service_name(&self) -> &'static str {
        "StarterCharacterScripts"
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

#[derive(Debug, Clone)]
pub struct StarterPlayer {
    pub instance_id: InstanceId,
    pub starter_player_scripts_id: InstanceId,
    pub starter_character_scripts_id: InstanceId,
    pub character_walk_speed: f32,
    pub character_jump_power: f32,
    pub character_jump_height: f32,
    pub character_max_slope_angle: f32,
    pub character_use_jump_power: bool,
    pub camera_max_zoom_distance: f32,
    pub camera_min_zoom_distance: f32,
    pub auto_jump_enabled: bool,
    pub enable_mouse_lock_option: bool,
    pub health_display_distance: f32,
    pub name_display_distance: f32,
    pub load_character_appearance: bool,
}

impl StarterPlayer {
    pub fn new(
        instance_id: InstanceId,
        starter_player_scripts_id: InstanceId,
        starter_character_scripts_id: InstanceId,
    ) -> Self {
        Self {
            instance_id,
            starter_player_scripts_id,
            starter_character_scripts_id,
            character_walk_speed: 16.0,
            character_jump_power: 50.0,
            character_jump_height: 7.2,
            character_max_slope_angle: 89.0,
            character_use_jump_power: true,
            camera_max_zoom_distance: 128.0,
            camera_min_zoom_distance: 0.5,
            auto_jump_enabled: true,
            enable_mouse_lock_option: true,
            health_display_distance: 100.0,
            name_display_distance: 100.0,
            load_character_appearance: true,
        }
    }
}

impl RobloxService for StarterPlayer {
    fn service_name(&self) -> &'static str {
        "StarterPlayer"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "CharacterWalkSpeed" => Some(PropertyValue::Float(self.character_walk_speed as f64)),
            "CharacterJumpPower" => Some(PropertyValue::Float(self.character_jump_power as f64)),
            "CharacterJumpHeight" => Some(PropertyValue::Float(self.character_jump_height as f64)),
            "CharacterMaxSlopeAngle" => {
                Some(PropertyValue::Float(self.character_max_slope_angle as f64))
            }
            "CharacterUseJumpPower" => Some(PropertyValue::Bool(self.character_use_jump_power)),
            "CameraMaxZoomDistance" => {
                Some(PropertyValue::Float(self.camera_max_zoom_distance as f64))
            }
            "CameraMinZoomDistance" => {
                Some(PropertyValue::Float(self.camera_min_zoom_distance as f64))
            }
            "AutoJumpEnabled" => Some(PropertyValue::Bool(self.auto_jump_enabled)),
            "EnableMouseLockOption" => Some(PropertyValue::Bool(self.enable_mouse_lock_option)),
            "HealthDisplayDistance" => {
                Some(PropertyValue::Float(self.health_display_distance as f64))
            }
            "NameDisplayDistance" => Some(PropertyValue::Float(self.name_display_distance as f64)),
            "LoadCharacterAppearance" => Some(PropertyValue::Bool(self.load_character_appearance)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "CharacterWalkSpeed" => {
                if let Some(f) = value.as_f32() {
                    self.character_walk_speed = f;
                    return true;
                }
            }
            "CharacterJumpPower" => {
                if let Some(f) = value.as_f32() {
                    self.character_jump_power = f;
                    return true;
                }
            }
            "CharacterJumpHeight" => {
                if let Some(f) = value.as_f32() {
                    self.character_jump_height = f;
                    return true;
                }
            }
            "CharacterUseJumpPower" => {
                if let Some(b) = value.as_bool() {
                    self.character_use_jump_power = b;
                    return true;
                }
            }
            "CameraMaxZoomDistance" => {
                if let Some(f) = value.as_f32() {
                    self.camera_max_zoom_distance = f;
                    return true;
                }
            }
            "CameraMinZoomDistance" => {
                if let Some(f) = value.as_f32() {
                    self.camera_min_zoom_distance = f;
                    return true;
                }
            }
            "AutoJumpEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.auto_jump_enabled = b;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

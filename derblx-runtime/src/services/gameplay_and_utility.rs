use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, KeyCode, MessageType, PropertyValue, Vector2};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ProximityPromptData {
    pub instance_id: InstanceId,
    pub action_text: String,
    pub object_text: String,
    pub hold_duration: f32,
    pub max_activation_distance: f32,
    pub keyboard_key_code: KeyCode,
    pub enabled: bool,
    pub triggered: RBXScriptSignal<i64>,
    pub trigger_ended: RBXScriptSignal<i64>,
    pub prompt_button_hold_began: RBXScriptSignal<i64>,
    pub prompt_button_hold_ended: RBXScriptSignal<i64>,
}

impl ProximityPromptData {
    pub fn new(instance_id: InstanceId, action_text: impl Into<String>) -> Self {
        Self {
            instance_id,
            action_text: action_text.into(),
            object_text: String::new(),
            hold_duration: 0.0,
            max_activation_distance: 10.0,
            keyboard_key_code: KeyCode::E,
            enabled: true,
            triggered: RBXScriptSignal::new("Triggered"),
            trigger_ended: RBXScriptSignal::new("TriggerEnded"),
            prompt_button_hold_began: RBXScriptSignal::new("PromptButtonHoldBegan"),
            prompt_button_hold_ended: RBXScriptSignal::new("PromptButtonHoldEnded"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ProximityPromptService {
    pub instance_id: InstanceId,
    pub enabled: bool,
    pub max_prompts_visible: i32,
    pub prompts: HashMap<InstanceId, ProximityPromptData>,
    pub prompt_triggered: RBXScriptSignal<(InstanceId, i64)>,
    pub prompt_trigger_ended: RBXScriptSignal<(InstanceId, i64)>,
    pub prompt_button_hold_began: RBXScriptSignal<(InstanceId, i64)>,
    pub prompt_button_hold_ended: RBXScriptSignal<(InstanceId, i64)>,
}

impl ProximityPromptService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            enabled: true,
            max_prompts_visible: 16,
            prompts: HashMap::new(),
            prompt_triggered: RBXScriptSignal::new("PromptTriggered"),
            prompt_trigger_ended: RBXScriptSignal::new("PromptTriggerEnded"),
            prompt_button_hold_began: RBXScriptSignal::new("PromptButtonHoldBegan"),
            prompt_button_hold_ended: RBXScriptSignal::new("PromptButtonHoldEnded"),
        }
    }

    pub fn register_prompt(
        &mut self,
        instance_id: InstanceId,
        action_text: impl Into<String>,
    ) -> &mut ProximityPromptData {
        self.prompts
            .entry(instance_id)
            .or_insert_with(|| ProximityPromptData::new(instance_id, action_text))
    }

    pub fn trigger_prompt(&self, prompt_id: InstanceId, player_user_id: i64) -> bool {
        if !self.enabled {
            return false;
        }
        if let Some(prompt) = self.prompts.get(&prompt_id) {
            if !prompt.enabled {
                return false;
            }
            prompt.triggered.fire(player_user_id);
        }
        self.prompt_triggered.fire((prompt_id, player_user_id));
        true
    }
}

impl RobloxService for ProximityPromptService {
    fn service_name(&self) -> &'static str {
        "ProximityPromptService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "Enabled" => Some(PropertyValue::Bool(self.enabled)),
            "MaxPromptsVisible" => Some(PropertyValue::Int(self.max_prompts_visible as i64)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "Enabled" => {
                if let Some(b) = value.as_bool() {
                    self.enabled = b;
                    return true;
                }
            }
            "MaxPromptsVisible" => {
                if let Some(i) = value.as_i64() {
                    self.max_prompts_visible = i as i32;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct GuiService {
    pub instance_id: InstanceId,
    pub menu_is_open: bool,
    pub selected_object: Option<InstanceId>,
    pub auto_select_gui_enabled: bool,
    pub gui_navigation_enabled: bool,
    pub touch_controls_enabled: bool,
    pub topbar_inset_tl: Vector2,
    pub topbar_inset_br: Vector2,
    pub menu_opened: RBXScriptSignal<()>,
    pub menu_closed: RBXScriptSignal<()>,
}

impl GuiService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            menu_is_open: false,
            selected_object: None,
            auto_select_gui_enabled: true,
            gui_navigation_enabled: true,
            touch_controls_enabled: true,
            topbar_inset_tl: Vector2::new(0.0, 36.0),
            topbar_inset_br: Vector2::ZERO,
            menu_opened: RBXScriptSignal::new("MenuOpened"),
            menu_closed: RBXScriptSignal::new("MenuClosed"),
        }
    }

    pub fn get_gui_inset(&self) -> (Vector2, Vector2) {
        (self.topbar_inset_tl, self.topbar_inset_br)
    }

    pub fn is_ten_foot_interface(&self) -> bool {
        false
    }

    pub fn set_menu_is_open(&mut self, open: bool) {
        if self.menu_is_open != open {
            self.menu_is_open = open;
            if open {
                self.menu_opened.fire(());
            } else {
                self.menu_closed.fire(());
            }
        }
    }
}

impl RobloxService for GuiService {
    fn service_name(&self) -> &'static str {
        "GuiService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "MenuIsOpen" => Some(PropertyValue::Bool(self.menu_is_open)),
            "AutoSelectGuiEnabled" => Some(PropertyValue::Bool(self.auto_select_gui_enabled)),
            "GuiNavigationEnabled" => Some(PropertyValue::Bool(self.gui_navigation_enabled)),
            "TouchControlsEnabled" => Some(PropertyValue::Bool(self.touch_controls_enabled)),
            "SelectedObject" => Some(PropertyValue::InstanceRef(self.selected_object)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "AutoSelectGuiEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.auto_select_gui_enabled = b;
                    return true;
                }
            }
            "GuiNavigationEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.gui_navigation_enabled = b;
                    return true;
                }
            }
            "TouchControlsEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.touch_controls_enabled = b;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct MessagingService {
    pub instance_id: InstanceId,
    topics: HashMap<String, RBXScriptSignal<PropertyValue>>,
}

impl MessagingService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            topics: HashMap::new(),
        }
    }

    pub fn publish_async(&mut self, topic: &str, data: PropertyValue) {
        let sig = self
            .topics
            .entry(topic.to_string())
            .or_insert_with(|| RBXScriptSignal::new(format!("Topic({})", topic)));
        sig.fire(data);
    }

    pub fn subscribe_async<F>(
        &mut self,
        topic: &str,
        callback: F,
    ) -> crate::signal::RBXScriptConnection
    where
        F: FnMut(&PropertyValue) + Send + 'static,
    {
        let sig = self
            .topics
            .entry(topic.to_string())
            .or_insert_with(|| RBXScriptSignal::new(format!("Topic({})", topic)));
        sig.connect(callback)
    }
}

impl RobloxService for MessagingService {
    fn service_name(&self) -> &'static str {
        "MessagingService"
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEntry {
    pub message: String,
    pub message_type: MessageType,
    pub timestamp: f64,
}

#[derive(Debug, Clone)]
pub struct LogService {
    pub instance_id: InstanceId,
    history: Vec<LogEntry>,
    pub message_out: RBXScriptSignal<(String, MessageType)>,
}

impl LogService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            history: Vec::new(),
            message_out: RBXScriptSignal::new("MessageOut"),
        }
    }

    pub fn log(&mut self, message: impl Into<String>, message_type: MessageType, timestamp: f64) {
        let message = message.into();
        self.history.push(LogEntry {
            message: message.clone(),
            message_type,
            timestamp,
        });
        self.message_out.fire((message, message_type));
    }

    pub fn get_log_history(&self) -> &[LogEntry] {
        &self.history
    }

    pub fn clear_output(&mut self) {
        self.history.clear();
    }
}

impl RobloxService for LogService {
    fn service_name(&self) -> &'static str {
        "LogService"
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
pub struct LocalizationService {
    pub instance_id: InstanceId,
    pub roblox_locale_id: String,
    pub system_locale_id: String,
    translations: HashMap<(String, String), String>,
}

impl LocalizationService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            roblox_locale_id: "en-us".to_string(),
            system_locale_id: "en-us".to_string(),
            translations: HashMap::new(),
        }
    }

    pub fn set_translation(
        &mut self,
        key: impl Into<String>,
        locale: impl Into<String>,
        value: impl Into<String>,
    ) {
        self.translations
            .insert((key.into(), locale.into().to_lowercase()), value.into());
    }

    pub fn translate(&self, key: &str, locale: Option<&str>) -> String {
        let loc = locale.unwrap_or(&self.roblox_locale_id).to_lowercase();
        self.translations
            .get(&(key.to_string(), loc))
            .cloned()
            .unwrap_or_else(|| key.to_string())
    }
}

impl RobloxService for LocalizationService {
    fn service_name(&self) -> &'static str {
        "LocalizationService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "RobloxLocaleId" => Some(PropertyValue::String(self.roblox_locale_id.clone())),
            "SystemLocaleId" => Some(PropertyValue::String(self.system_locale_id.clone())),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "RobloxLocaleId" => {
                if let Some(s) = value.as_str() {
                    self.roblox_locale_id = s.to_string();
                    return true;
                }
            }
            "SystemLocaleId" => {
                if let Some(s) = value.as_str() {
                    self.system_locale_id = s.to_string();
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolicyInfo {
    pub are_ads_allowed: bool,
    pub are_paid_random_items_restricted: bool,
    pub allowed_external_link_references: Vec<String>,
    pub is_paid_item_trading_allowed: bool,
    pub is_subject_to_china_policies: bool,
}

impl Default for PolicyInfo {
    fn default() -> Self {
        Self {
            are_ads_allowed: true,
            are_paid_random_items_restricted: false,
            allowed_external_link_references: vec![
                "Discord".to_string(),
                "YouTube".to_string(),
                "X".to_string(),
            ],
            is_paid_item_trading_allowed: true,
            is_subject_to_china_policies: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PolicyService {
    pub instance_id: InstanceId,
    player_policies: HashMap<i64, PolicyInfo>,
}

impl PolicyService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            player_policies: HashMap::new(),
        }
    }

    pub fn set_policy_for_player(&mut self, user_id: i64, policy: PolicyInfo) {
        self.player_policies.insert(user_id, policy);
    }

    pub fn get_policy_info_for_player_async(&self, user_id: i64) -> PolicyInfo {
        self.player_policies
            .get(&user_id)
            .cloned()
            .unwrap_or_default()
    }
}

impl RobloxService for PolicyService {
    fn service_name(&self) -> &'static str {
        "PolicyService"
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalyticsEventRecord {
    pub category: String,
    pub user_id: i64,
    pub event_name: String,
    pub value: f64,
}

#[derive(Debug, Clone)]
pub struct AnalyticsService {
    pub instance_id: InstanceId,
    pub events: Vec<AnalyticsEventRecord>,
}

impl AnalyticsService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            events: Vec::new(),
        }
    }

    pub fn log_custom_event(&mut self, user_id: i64, event_name: impl Into<String>, value: f64) {
        self.events.push(AnalyticsEventRecord {
            category: "Custom".to_string(),
            user_id,
            event_name: event_name.into(),
            value,
        });
    }

    pub fn log_economy_event(
        &mut self,
        user_id: i64,
        currency_type: impl Into<String>,
        amount: f64,
    ) {
        self.events.push(AnalyticsEventRecord {
            category: "Economy".to_string(),
            user_id,
            event_name: currency_type.into(),
            value: amount,
        });
    }

    pub fn log_funnel_step_event(&mut self, user_id: i64, funnel_name: impl Into<String>, step: i32) {
        self.events.push(AnalyticsEventRecord {
            category: "Funnel".to_string(),
            user_id,
            event_name: funnel_name.into(),
            value: step as f64,
        });
    }
}

impl RobloxService for AnalyticsService {
    fn service_name(&self) -> &'static str {
        "AnalyticsService"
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
pub struct AssetService {
    pub instance_id: InstanceId,
    pub created_places: Vec<(i64, String)>,
}

impl AssetService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            created_places: Vec::new(),
        }
    }

    pub fn create_place_async(&mut self, place_name: impl Into<String>, template_id: i64) -> i64 {
        let new_place_id = template_id + (self.created_places.len() as i64) + 1;
        self.created_places.push((new_place_id, place_name.into()));
        new_place_id
    }
}

impl RobloxService for AssetService {
    fn service_name(&self) -> &'static str {
        "AssetService"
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
pub struct InsertService {
    pub instance_id: InstanceId,
    registered_assets: HashMap<i64, InstanceId>,
}

impl InsertService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            registered_assets: HashMap::new(),
        }
    }

    pub fn register_asset(&mut self, asset_id: i64, template_instance_id: InstanceId) {
        self.registered_assets
            .insert(asset_id, template_instance_id);
    }

    pub fn load_asset(&self, tree: &mut InstanceTree, asset_id: i64) -> InstanceId {
        let model_id = tree.create_instance("Model", format!("Asset_{}", asset_id), None);
        if let Some(&template_id) = self.registered_assets.get(&asset_id) {
            if let Some(cloned) = tree.clone_instance(template_id) {
                tree.set_parent(cloned, Some(model_id));
            }
        }
        model_id
    }
}

impl RobloxService for InsertService {
    fn service_name(&self) -> &'static str {
        "InsertService"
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
pub struct Selection {
    pub instance_id: InstanceId,
    selected: Vec<InstanceId>,
    pub selection_changed: RBXScriptSignal<Vec<InstanceId>>,
}

impl Selection {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            selected: Vec::new(),
            selection_changed: RBXScriptSignal::new("SelectionChanged"),
        }
    }

    pub fn get(&self) -> &[InstanceId] {
        &self.selected
    }

    pub fn set(&mut self, instances: Vec<InstanceId>) {
        self.selected = instances.clone();
        self.selection_changed.fire(instances);
    }
}

impl RobloxService for Selection {
    fn service_name(&self) -> &'static str {
        "Selection"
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
pub struct ChangeHistoryService {
    pub instance_id: InstanceId,
    pub enabled: bool,
    undo_stack: Vec<String>,
    redo_stack: Vec<String>,
    pub on_undo: RBXScriptSignal<String>,
    pub on_redo: RBXScriptSignal<String>,
}

impl ChangeHistoryService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            enabled: true,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            on_undo: RBXScriptSignal::new("OnUndo"),
            on_redo: RBXScriptSignal::new("OnRedo"),
        }
    }

    pub fn set_waypoint(&mut self, name: impl Into<String>) {
        if self.enabled {
            self.undo_stack.push(name.into());
            self.redo_stack.clear();
        }
    }

    pub fn undo(&mut self) -> Option<String> {
        if let Some(waypoint) = self.undo_stack.pop() {
            self.redo_stack.push(waypoint.clone());
            self.on_undo.fire(waypoint.clone());
            Some(waypoint)
        } else {
            None
        }
    }

    pub fn redo(&mut self) -> Option<String> {
        if let Some(waypoint) = self.redo_stack.pop() {
            self.undo_stack.push(waypoint.clone());
            self.on_redo.fire(waypoint.clone());
            Some(waypoint)
        } else {
            None
        }
    }

    pub fn get_can_undo(&self) -> (bool, Option<&str>) {
        (
            !self.undo_stack.is_empty(),
            self.undo_stack.last().map(|s| s.as_str()),
        )
    }

    pub fn get_can_redo(&self) -> (bool, Option<&str>) {
        (
            !self.redo_stack.is_empty(),
            self.redo_stack.last().map(|s| s.as_str()),
        )
    }
}

impl RobloxService for ChangeHistoryService {
    fn service_name(&self) -> &'static str {
        "ChangeHistoryService"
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

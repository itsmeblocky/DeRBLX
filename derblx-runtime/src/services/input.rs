use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{
    InputObject, InstanceId, KeyCode, PropertyValue, UDim2, UserInputState, UserInputType,
    Vector2, Vector3,
};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct UserInputService {
    pub instance_id: InstanceId,
    pub mouse_enabled: bool,
    pub keyboard_enabled: bool,
    pub touch_enabled: bool,
    pub gamepad_enabled: bool,
    pub vr_enabled: bool,
    pub accelerometer_enabled: bool,
    pub gyroscope_enabled: bool,
    pub mouse_icon_enabled: bool,
    pub mouse_delta_sensitivity: f32,
    pub mouse_behavior: String,
    pub mouse_location: Vector2,
    pub mouse_delta: Vector2,
    pub focused_text_box: Option<InstanceId>,
    keys_down: HashSet<KeyCode>,
    mouse_buttons_down: HashSet<UserInputType>,
    pub input_began: RBXScriptSignal<(InputObject, bool)>,
    pub input_changed: RBXScriptSignal<(InputObject, bool)>,
    pub input_ended: RBXScriptSignal<(InputObject, bool)>,
    pub jump_request: RBXScriptSignal<()>,
    pub window_focused: RBXScriptSignal<()>,
    pub window_focus_released: RBXScriptSignal<()>,
}

impl UserInputService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            mouse_enabled: true,
            keyboard_enabled: true,
            touch_enabled: false,
            gamepad_enabled: false,
            vr_enabled: false,
            accelerometer_enabled: false,
            gyroscope_enabled: false,
            mouse_icon_enabled: true,
            mouse_delta_sensitivity: 1.0,
            mouse_behavior: "Default".to_string(),
            mouse_location: Vector2::ZERO,
            mouse_delta: Vector2::ZERO,
            focused_text_box: None,
            keys_down: HashSet::new(),
            mouse_buttons_down: HashSet::new(),
            input_began: RBXScriptSignal::new("InputBegan"),
            input_changed: RBXScriptSignal::new("InputChanged"),
            input_ended: RBXScriptSignal::new("InputEnded"),
            jump_request: RBXScriptSignal::new("JumpRequest"),
            window_focused: RBXScriptSignal::new("WindowFocused"),
            window_focus_released: RBXScriptSignal::new("WindowFocusReleased"),
        }
    }

    pub fn is_key_down(&self, key_code: KeyCode) -> bool {
        self.keys_down.contains(&key_code)
    }

    pub fn is_mouse_button_pressed(&self, button: UserInputType) -> bool {
        self.mouse_buttons_down.contains(&button)
    }

    pub fn get_keys_pressed(&self) -> Vec<KeyCode> {
        self.keys_down.iter().copied().collect()
    }

    pub fn get_mouse_buttons_pressed(&self) -> Vec<UserInputType> {
        self.mouse_buttons_down.iter().copied().collect()
    }

    pub fn get_mouse_location(&self) -> Vector2 {
        self.mouse_location
    }

    pub fn get_mouse_delta(&self) -> Vector2 {
        self.mouse_delta
    }

    pub fn get_focused_text_box(&self) -> Option<InstanceId> {
        self.focused_text_box
    }

    pub fn get_string_for_key_code(&self, key_code: KeyCode) -> String {
        format!("{:?}", key_code)
    }

    pub fn simulate_key_press(&mut self, key_code: KeyCode, game_processed: bool) {
        self.keys_down.insert(key_code);
        let obj = InputObject {
            user_input_type: UserInputType::Keyboard,
            user_input_state: UserInputState::Begin,
            key_code,
            position: Vector3::ZERO,
            delta: Vector3::ZERO,
        };
        if key_code == KeyCode::Space && !game_processed {
            self.jump_request.fire(());
        }
        self.input_began.fire((obj, game_processed));
    }

    pub fn simulate_key_release(&mut self, key_code: KeyCode, game_processed: bool) {
        self.keys_down.remove(&key_code);
        let obj = InputObject {
            user_input_type: UserInputType::Keyboard,
            user_input_state: UserInputState::End,
            key_code,
            position: Vector3::ZERO,
            delta: Vector3::ZERO,
        };
        self.input_ended.fire((obj, game_processed));
    }

    pub fn simulate_mouse_move(&mut self, new_location: Vector2, game_processed: bool) {
        let delta = Vector2::new(
            new_location.x - self.mouse_location.x,
            new_location.y - self.mouse_location.y,
        );
        self.mouse_location = new_location;
        self.mouse_delta = delta;
        let obj = InputObject {
            user_input_type: UserInputType::MouseMovement,
            user_input_state: UserInputState::Change,
            key_code: KeyCode::Unknown,
            position: Vector3::new(new_location.x, new_location.y, 0.0),
            delta: Vector3::new(delta.x, delta.y, 0.0),
        };
        self.input_changed.fire((obj, game_processed));
    }

    pub fn set_mouse_location(&mut self, x: f32, y: f32) {
        self.simulate_mouse_move(Vector2::new(x, y), false);
    }

    pub fn simulate_mouse_button(
        &mut self,
        button: UserInputType,
        state: UserInputState,
        pos: Vector2,
        game_processed: bool,
    ) {
        self.mouse_location = pos;
        let obj = InputObject {
            user_input_type: button,
            user_input_state: state,
            key_code: KeyCode::Unknown,
            position: Vector3::new(pos.x, pos.y, 0.0),
            delta: Vector3::ZERO,
        };
        match state {
            UserInputState::Begin => {
                self.mouse_buttons_down.insert(button);
                self.input_began.fire((obj, game_processed));
            }
            UserInputState::End | UserInputState::Cancel => {
                self.mouse_buttons_down.remove(&button);
                self.input_ended.fire((obj, game_processed));
            }
            UserInputState::Change | UserInputState::None => {
                self.input_changed.fire((obj, game_processed));
            }
        }
    }

    pub fn simulate_key_input(
        &mut self,
        key_code: KeyCode,
        state: UserInputState,
        game_processed: bool,
    ) {
        match state {
            UserInputState::Begin => self.simulate_key_press(key_code, game_processed),
            UserInputState::End | UserInputState::Cancel => {
                self.simulate_key_release(key_code, game_processed)
            }
            UserInputState::Change | UserInputState::None => {}
        }
    }
}

impl RobloxService for UserInputService {
    fn service_name(&self) -> &'static str {
        "UserInputService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "MouseEnabled" => Some(PropertyValue::Bool(self.mouse_enabled)),
            "KeyboardEnabled" => Some(PropertyValue::Bool(self.keyboard_enabled)),
            "TouchEnabled" => Some(PropertyValue::Bool(self.touch_enabled)),
            "GamepadEnabled" => Some(PropertyValue::Bool(self.gamepad_enabled)),
            "VREnabled" => Some(PropertyValue::Bool(self.vr_enabled)),
            "MouseIconEnabled" => Some(PropertyValue::Bool(self.mouse_icon_enabled)),
            "MouseDeltaSensitivity" => {
                Some(PropertyValue::Float(self.mouse_delta_sensitivity as f64))
            }
            "MouseBehavior" => Some(PropertyValue::String(self.mouse_behavior.clone())),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "MouseIconEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.mouse_icon_enabled = b;
                    return true;
                }
            }
            "MouseDeltaSensitivity" => {
                if let Some(f) = value.as_f32() {
                    self.mouse_delta_sensitivity = f;
                    return true;
                }
            }
            "MouseBehavior" => {
                if let Some(s) = value.as_str() {
                    self.mouse_behavior = s.to_string();
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

pub type ActionCallback =
    Arc<Mutex<Box<dyn FnMut(&str, UserInputState, &InputObject) + Send + 'static>>>;

#[derive(Clone)]
pub struct BoundAction {
    pub action_name: String,
    pub create_touch_button: bool,
    pub priority: i32,
    pub input_types: Vec<KeyCode>,
    pub title: String,
    pub description: String,
    pub image: String,
    pub position: UDim2,
    callback: ActionCallback,
}

impl std::fmt::Debug for BoundAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BoundAction")
            .field("action_name", &self.action_name)
            .field("priority", &self.priority)
            .field("input_types", &self.input_types)
            .finish()
    }
}

#[derive(Debug, Clone)]
pub struct ContextActionService {
    pub instance_id: InstanceId,
    actions: HashMap<String, BoundAction>,
}

impl ContextActionService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            actions: HashMap::new(),
        }
    }

    pub fn bind_action<F>(
        &mut self,
        action_name: impl Into<String>,
        callback: F,
        create_touch_button: bool,
        input_types: Vec<KeyCode>,
    ) where
        F: FnMut(&str, UserInputState, &InputObject) + Send + 'static,
    {
        self.bind_action_at_priority(
            action_name,
            callback,
            create_touch_button,
            2000,
            input_types,
        );
    }

    pub fn bind_action_at_priority<F>(
        &mut self,
        action_name: impl Into<String>,
        callback: F,
        create_touch_button: bool,
        priority: i32,
        input_types: Vec<KeyCode>,
    ) where
        F: FnMut(&str, UserInputState, &InputObject) + Send + 'static,
    {
        let action_name = action_name.into();
        self.actions.insert(
            action_name.clone(),
            BoundAction {
                action_name,
                create_touch_button,
                priority,
                input_types,
                title: String::new(),
                description: String::new(),
                image: String::new(),
                position: UDim2::default(),
                callback: Arc::new(Mutex::new(Box::new(callback))),
            },
        );
    }

    pub fn unbind_action(&mut self, action_name: &str) -> bool {
        self.actions.remove(action_name).is_some()
    }

    pub fn unbind_all_actions(&mut self) {
        self.actions.clear();
    }

    pub fn get_bound_action_info(&self, action_name: &str) -> Option<&BoundAction> {
        self.actions.get(action_name)
    }

    pub fn get_all_bound_action_info(&self) -> &HashMap<String, BoundAction> {
        &self.actions
    }

    pub fn set_title(&mut self, action_name: &str, title: impl Into<String>) {
        if let Some(a) = self.actions.get_mut(action_name) {
            a.title = title.into();
        }
    }

    pub fn set_description(&mut self, action_name: &str, description: impl Into<String>) {
        if let Some(a) = self.actions.get_mut(action_name) {
            a.description = description.into();
        }
    }

    pub fn set_image(&mut self, action_name: &str, image: impl Into<String>) {
        if let Some(a) = self.actions.get_mut(action_name) {
            a.image = image.into();
        }
    }

    pub fn set_position(&mut self, action_name: &str, position: UDim2) {
        if let Some(a) = self.actions.get_mut(action_name) {
            a.position = position;
        }
    }

    pub fn dispatch_input(&self, input: &InputObject) {
        let mut matching: Vec<&BoundAction> = self
            .actions
            .values()
            .filter(|a| a.input_types.contains(&input.key_code))
            .collect();
        matching.sort_by(|a, b| b.priority.cmp(&a.priority));

        for action in matching {
            if let Ok(mut cb) = action.callback.lock() {
                (cb)(&action.action_name, input.user_input_state, input);
            }
        }
    }

    pub fn process_input(&self, state: UserInputState, key_code: KeyCode) {
        let obj = InputObject {
            user_input_type: UserInputType::Keyboard,
            user_input_state: state,
            key_code,
            position: Vector3::ZERO,
            delta: Vector3::ZERO,
        };
        self.dispatch_input(&obj);
    }
}

impl RobloxService for ContextActionService {
    fn service_name(&self) -> &'static str {
        "ContextActionService"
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

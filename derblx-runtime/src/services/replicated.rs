use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, PropertyValue};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct RemoteEvent {
    pub instance_id: InstanceId,
    pub name: String,
    pub on_server_event: RBXScriptSignal<(i64, Vec<PropertyValue>)>,
    pub on_client_event: RBXScriptSignal<(Option<i64>, Vec<PropertyValue>)>,
}

impl RemoteEvent {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            on_server_event: RBXScriptSignal::new("OnServerEvent"),
            on_client_event: RBXScriptSignal::new("OnClientEvent"),
        }
    }

    pub fn fire_server(&self, player_user_id: i64, args: Vec<PropertyValue>) {
        self.on_server_event.fire((player_user_id, args));
    }

    pub fn fire_client(&self, player_user_id: i64, args: Vec<PropertyValue>) {
        self.on_client_event.fire((Some(player_user_id), args));
    }

    pub fn fire_all_clients(&self, args: Vec<PropertyValue>) {
        self.on_client_event.fire((None, args));
    }
}

pub type ServerInvokeCallback =
    Arc<Mutex<Box<dyn FnMut(i64, Vec<PropertyValue>) -> PropertyValue + Send + 'static>>>;
pub type ClientInvokeCallback =
    Arc<Mutex<Box<dyn FnMut(Vec<PropertyValue>) -> PropertyValue + Send + 'static>>>;

#[derive(Clone)]
pub struct RemoteFunction {
    pub instance_id: InstanceId,
    pub name: String,
    on_server_invoke: Option<ServerInvokeCallback>,
    on_client_invoke: Option<ClientInvokeCallback>,
}

impl std::fmt::Debug for RemoteFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RemoteFunction")
            .field("instance_id", &self.instance_id)
            .field("name", &self.name)
            .field("has_server_invoke", &self.on_server_invoke.is_some())
            .field("has_client_invoke", &self.on_client_invoke.is_some())
            .finish()
    }
}

impl RemoteFunction {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            on_server_invoke: None,
            on_client_invoke: None,
        }
    }

    pub fn set_on_server_invoke<F>(&mut self, callback: F)
    where
        F: FnMut(i64, Vec<PropertyValue>) -> PropertyValue + Send + 'static,
    {
        self.on_server_invoke = Some(Arc::new(Mutex::new(Box::new(callback))));
    }

    pub fn set_on_client_invoke<F>(&mut self, callback: F)
    where
        F: FnMut(Vec<PropertyValue>) -> PropertyValue + Send + 'static,
    {
        self.on_client_invoke = Some(Arc::new(Mutex::new(Box::new(callback))));
    }

    pub fn invoke_server(&self, player_user_id: i64, args: Vec<PropertyValue>) -> PropertyValue {
        if let Some(cb) = &self.on_server_invoke {
            if let Ok(mut guard) = cb.lock() {
                return (guard)(player_user_id, args);
            }
        }
        PropertyValue::Nil
    }

    pub fn invoke_client(&self, _player_user_id: i64, args: Vec<PropertyValue>) -> PropertyValue {
        if let Some(cb) = &self.on_client_invoke {
            if let Ok(mut guard) = cb.lock() {
                return (guard)(args);
            }
        }
        PropertyValue::Nil
    }
}

#[derive(Debug, Clone)]
pub struct BindableEvent {
    pub instance_id: InstanceId,
    pub name: String,
    pub event: RBXScriptSignal<Vec<PropertyValue>>,
}

impl BindableEvent {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            event: RBXScriptSignal::new("Event"),
        }
    }

    pub fn fire(&self, args: Vec<PropertyValue>) {
        self.event.fire(args);
    }
}

#[derive(Clone)]
pub struct BindableFunction {
    pub instance_id: InstanceId,
    pub name: String,
    on_invoke: Option<ClientInvokeCallback>,
}

impl std::fmt::Debug for BindableFunction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("BindableFunction")
            .field("instance_id", &self.instance_id)
            .field("name", &self.name)
            .field("has_on_invoke", &self.on_invoke.is_some())
            .finish()
    }
}

impl BindableFunction {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            on_invoke: None,
        }
    }

    pub fn set_on_invoke<F>(&mut self, callback: F)
    where
        F: FnMut(Vec<PropertyValue>) -> PropertyValue + Send + 'static,
    {
        self.on_invoke = Some(Arc::new(Mutex::new(Box::new(callback))));
    }

    pub fn invoke(&self, args: Vec<PropertyValue>) -> PropertyValue {
        if let Some(cb) = &self.on_invoke {
            if let Ok(mut guard) = cb.lock() {
                return (guard)(args);
            }
        }
        PropertyValue::Nil
    }
}

#[derive(Debug, Clone)]
pub struct ReplicatedStorage {
    pub instance_id: InstanceId,
    pub remote_events: HashMap<InstanceId, RemoteEvent>,
    pub remote_functions: HashMap<InstanceId, RemoteFunction>,
    pub bindable_events: HashMap<InstanceId, BindableEvent>,
    pub bindable_functions: HashMap<InstanceId, BindableFunction>,
}

impl ReplicatedStorage {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            remote_events: HashMap::new(),
            remote_functions: HashMap::new(),
            bindable_events: HashMap::new(),
            bindable_functions: HashMap::new(),
        }
    }

    pub fn register_remote_event(
        &mut self,
        instance_id: InstanceId,
        name: impl Into<String>,
    ) -> &mut RemoteEvent {
        self.remote_events
            .entry(instance_id)
            .or_insert_with(|| RemoteEvent::new(instance_id, name))
    }

    pub fn register_remote_function(
        &mut self,
        instance_id: InstanceId,
        name: impl Into<String>,
    ) -> &mut RemoteFunction {
        self.remote_functions
            .entry(instance_id)
            .or_insert_with(|| RemoteFunction::new(instance_id, name))
    }

    pub fn register_bindable_event(
        &mut self,
        instance_id: InstanceId,
        name: impl Into<String>,
    ) -> &mut BindableEvent {
        self.bindable_events
            .entry(instance_id)
            .or_insert_with(|| BindableEvent::new(instance_id, name))
    }

    pub fn register_bindable_function(
        &mut self,
        instance_id: InstanceId,
        name: impl Into<String>,
    ) -> &mut BindableFunction {
        self.bindable_functions
            .entry(instance_id)
            .or_insert_with(|| BindableFunction::new(instance_id, name))
    }
}

impl RobloxService for ReplicatedStorage {
    fn service_name(&self) -> &'static str {
        "ReplicatedStorage"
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
pub struct ReplicatedFirst {
    pub instance_id: InstanceId,
    default_loading_gui_removed: bool,
    finished_replicating_state: bool,
    pub finished_replicating: RBXScriptSignal<()>,
    pub default_loading_gui_removed_signal: RBXScriptSignal<()>,
}

impl ReplicatedFirst {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            default_loading_gui_removed: false,
            finished_replicating_state: true,
            finished_replicating: RBXScriptSignal::new("FinishedReplicating"),
            default_loading_gui_removed_signal: RBXScriptSignal::new("DefaultLoadingGuiRemoved"),
        }
    }

    pub fn remove_default_loading_screen(&mut self) {
        if !self.default_loading_gui_removed {
            self.default_loading_gui_removed = true;
            self.default_loading_gui_removed_signal.fire(());
        }
    }

    pub fn is_default_loading_gui_removed(&self) -> bool {
        self.default_loading_gui_removed
    }

    pub fn is_finished_replicating(&self) -> bool {
        self.finished_replicating_state
    }

    pub fn mark_finished_replicating(&mut self) {
        self.finished_replicating_state = true;
        self.finished_replicating.fire(());
    }
}

impl RobloxService for ReplicatedFirst {
    fn service_name(&self) -> &'static str {
        "ReplicatedFirst"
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

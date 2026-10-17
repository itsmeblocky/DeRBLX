use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::types::{InstanceId, PropertyValue};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct ServerScriptEntry {
    pub instance_id: InstanceId,
    pub name: String,
    pub source: String,
    pub enabled: bool,
    pub run_count: u64,
}

#[derive(Debug, Clone)]
pub struct ServerScriptService {
    pub instance_id: InstanceId,
    pub load_string_enabled: bool,
    pub scripts: HashMap<InstanceId, ServerScriptEntry>,
}

impl ServerScriptService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            load_string_enabled: false,
            scripts: HashMap::new(),
        }
    }

    pub fn register_script(
        &mut self,
        tree: &mut InstanceTree,
        name: impl Into<String>,
        source: impl Into<String>,
        enabled: bool,
    ) -> InstanceId {
        let name = name.into();
        let source = source.into();
        let script_id = tree.create_instance("Script", name.clone(), Some(self.instance_id));
        if let Some(inst) = tree.get_mut(script_id) {
            inst.set_property("Source", PropertyValue::String(source.clone()));
            inst.set_property("Disabled", PropertyValue::Bool(!enabled));
            inst.set_property("Enabled", PropertyValue::Bool(enabled));
        }
        self.scripts.insert(
            script_id,
            ServerScriptEntry {
                instance_id: script_id,
                name,
                source,
                enabled,
                run_count: 0,
            },
        );
        script_id
    }

    pub fn enabled_scripts(&self) -> Vec<&ServerScriptEntry> {
        self.scripts.values().filter(|s| s.enabled).collect()
    }
}

impl RobloxService for ServerScriptService {
    fn service_name(&self) -> &'static str {
        "ServerScriptService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "LoadStringEnabled" => Some(PropertyValue::Bool(self.load_string_enabled)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "LoadStringEnabled" {
            if let Some(b) = value.as_bool() {
                self.load_string_enabled = b;
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct ServerStorage {
    pub instance_id: InstanceId,
    pub stored_templates: HashMap<String, InstanceId>,
}

impl ServerStorage {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            stored_templates: HashMap::new(),
        }
    }

    pub fn store_template(&mut self, tree: &mut InstanceTree, name: &str, asset_id: InstanceId) {
        tree.set_parent(asset_id, Some(self.instance_id));
        self.stored_templates.insert(name.to_string(), asset_id);
    }

    pub fn spawn_template(
        &self,
        tree: &mut InstanceTree,
        name: &str,
        target_parent: InstanceId,
    ) -> Option<InstanceId> {
        let template_id = self
            .stored_templates
            .get(name)
            .copied()
            .or_else(|| tree.find_first_child(self.instance_id, name, false))?;
        let cloned_id = tree.clone_instance(template_id)?;
        tree.set_parent(cloned_id, Some(target_parent));
        Some(cloned_id)
    }
}

impl RobloxService for ServerStorage {
    fn service_name(&self) -> &'static str {
        "ServerStorage"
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

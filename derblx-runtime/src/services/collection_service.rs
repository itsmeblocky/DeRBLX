use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, PropertyValue};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct CollectionService {
    pub instance_id: InstanceId,
    tag_to_instances: HashMap<String, HashSet<InstanceId>>,
    instance_to_tags: HashMap<InstanceId, HashSet<String>>,
    instance_added_signals: HashMap<String, RBXScriptSignal<InstanceId>>,
    instance_removed_signals: HashMap<String, RBXScriptSignal<InstanceId>>,
    pub tag_added: RBXScriptSignal<String>,
    pub tag_removed: RBXScriptSignal<String>,
}

impl CollectionService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            tag_to_instances: HashMap::new(),
            instance_to_tags: HashMap::new(),
            instance_added_signals: HashMap::new(),
            instance_removed_signals: HashMap::new(),
            tag_added: RBXScriptSignal::new("TagAdded"),
            tag_removed: RBXScriptSignal::new("TagRemoved"),
        }
    }

    pub fn add_tag(&mut self, target_id: InstanceId, tag: &str) {
        let is_new_tag = !self.tag_to_instances.contains_key(tag);
        let inserted = self
            .tag_to_instances
            .entry(tag.to_string())
            .or_default()
            .insert(target_id);
        self.instance_to_tags
            .entry(target_id)
            .or_default()
            .insert(tag.to_string());

        if is_new_tag {
            self.tag_added.fire(tag.to_string());
        }
        if inserted {
            if let Some(sig) = self.instance_added_signals.get(tag) {
                sig.fire(target_id);
            }
        }
    }

    pub fn remove_tag(&mut self, target_id: InstanceId, tag: &str) {
        let mut removed = false;
        let mut tag_became_empty = false;

        if let Some(set) = self.tag_to_instances.get_mut(tag) {
            removed = set.remove(&target_id);
            tag_became_empty = set.is_empty();
        }
        if tag_became_empty {
            self.tag_to_instances.remove(tag);
        }
        if let Some(tags) = self.instance_to_tags.get_mut(&target_id) {
            tags.remove(tag);
            if tags.is_empty() {
                self.instance_to_tags.remove(&target_id);
            }
        }

        if removed {
            if let Some(sig) = self.instance_removed_signals.get(tag) {
                sig.fire(target_id);
            }
        }
        if tag_became_empty {
            self.tag_removed.fire(tag.to_string());
        }
    }

    pub fn has_tag(&self, target_id: InstanceId, tag: &str) -> bool {
        self.instance_to_tags
            .get(&target_id)
            .map(|t| t.contains(tag))
            .unwrap_or(false)
    }

    pub fn get_tags(&self, target_id: InstanceId) -> Vec<String> {
        let mut tags: Vec<String> = self
            .instance_to_tags
            .get(&target_id)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default();
        tags.sort();
        tags
    }

    pub fn get_tagged(&self, tag: &str) -> Vec<InstanceId> {
        let mut ids: Vec<InstanceId> = self
            .tag_to_instances
            .get(tag)
            .map(|s| s.iter().copied().collect())
            .unwrap_or_default();
        ids.sort_unstable();
        ids
    }

    pub fn get_all_tags(&self) -> Vec<String> {
        let mut tags: Vec<String> = self.tag_to_instances.keys().cloned().collect();
        tags.sort();
        tags
    }

    pub fn get_instance_added_signal(&mut self, tag: &str) -> RBXScriptSignal<InstanceId> {
        self.instance_added_signals
            .entry(tag.to_string())
            .or_insert_with(|| RBXScriptSignal::new(format!("InstanceAdded({})", tag)))
            .clone()
    }

    pub fn get_instance_removed_signal(&mut self, tag: &str) -> RBXScriptSignal<InstanceId> {
        self.instance_removed_signals
            .entry(tag.to_string())
            .or_insert_with(|| RBXScriptSignal::new(format!("InstanceRemoved({})", tag)))
            .clone()
    }
}

impl RobloxService for CollectionService {
    fn service_name(&self) -> &'static str {
        "CollectionService"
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

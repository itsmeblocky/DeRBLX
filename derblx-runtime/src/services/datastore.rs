use crate::services::RobloxService;
use crate::types::{InstanceId, PropertyValue};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, VecDeque};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DataStoreEntry {
    pub value: PropertyValue,
    pub version: u64,
    pub user_ids: Vec<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GlobalDataStore {
    pub name: String,
    pub scope: String,
    entries: HashMap<String, Vec<DataStoreEntry>>,
}

impl GlobalDataStore {
    pub fn new(name: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope: scope.into(),
            entries: HashMap::new(),
        }
    }

    pub fn get_async(&self, key: &str) -> Option<PropertyValue> {
        self.entries
            .get(key)
            .and_then(|versions| versions.last())
            .map(|e| e.value.clone())
    }

    pub fn set_async(&mut self, key: &str, value: PropertyValue, user_ids: Vec<i64>) -> String {
        let versions = self.entries.entry(key.to_string()).or_default();
        let next_ver = versions.last().map(|v| v.version + 1).unwrap_or(1);
        versions.push(DataStoreEntry {
            value,
            version: next_ver,
            user_ids,
        });
        format!("v{}", next_ver)
    }

    pub fn update_async<F>(&mut self, key: &str, transform: F) -> Option<PropertyValue>
    where
        F: FnOnce(Option<PropertyValue>) -> Option<PropertyValue>,
    {
        let current = self.get_async(key);
        let new_val = transform(current)?;
        self.set_async(key, new_val.clone(), Vec::new());
        Some(new_val)
    }

    pub fn increment_async(&mut self, key: &str, delta: i64) -> Result<i64, String> {
        let current = match self.get_async(key) {
            Some(PropertyValue::Int(i)) => i,
            Some(PropertyValue::Float(f)) => f as i64,
            None => 0,
            Some(_) => return Err(format!("Key '{}' does not hold a numeric value", key)),
        };
        let next = current + delta;
        self.set_async(key, PropertyValue::Int(next), Vec::new());
        Ok(next)
    }

    pub fn remove_async(&mut self, key: &str) -> Option<PropertyValue> {
        self.entries
            .remove(key)
            .and_then(|mut v| v.pop())
            .map(|e| e.value)
    }

    pub fn list_keys_async(&self, prefix: &str) -> Vec<String> {
        let mut keys: Vec<String> = self
            .entries
            .keys()
            .filter(|k| k.starts_with(prefix))
            .cloned()
            .collect();
        keys.sort();
        keys
    }

    pub fn get_version_async(&self, key: &str, version: u64) -> Option<PropertyValue> {
        self.entries
            .get(key)?
            .iter()
            .find(|e| e.version == version)
            .map(|e| e.value.clone())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OrderedDataStore {
    pub name: String,
    pub scope: String,
    entries: HashMap<String, i64>,
}

impl OrderedDataStore {
    pub fn new(name: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            scope: scope.into(),
            entries: HashMap::new(),
        }
    }

    pub fn get_async(&self, key: &str) -> Option<i64> {
        self.entries.get(key).copied()
    }

    pub fn set_async(&mut self, key: &str, value: i64) {
        self.entries.insert(key.to_string(), value);
    }

    pub fn increment_async(&mut self, key: &str, delta: i64) -> i64 {
        let entry = self.entries.entry(key.to_string()).or_insert(0);
        *entry += delta;
        *entry
    }

    pub fn remove_async(&mut self, key: &str) -> Option<i64> {
        self.entries.remove(key)
    }

    pub fn get_sorted_async(
        &self,
        ascending: bool,
        page_size: usize,
        min_value: Option<i64>,
        max_value: Option<i64>,
    ) -> Vec<(String, i64)> {
        let mut items: Vec<(String, i64)> = self
            .entries
            .iter()
            .filter(|(_, &v)| {
                min_value.map(|min| v >= min).unwrap_or(true)
                    && max_value.map(|max| v <= max).unwrap_or(true)
            })
            .map(|(k, &v)| (k.clone(), v))
            .collect();

        if ascending {
            items.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        } else {
            items.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        }

        items.into_iter().take(page_size.max(1)).collect()
    }
}

#[derive(Debug, Clone)]
pub struct DataStoreService {
    pub instance_id: InstanceId,
    pub automatic_retry: bool,
    datastores: HashMap<(String, String), GlobalDataStore>,
    ordered_datastores: HashMap<(String, String), OrderedDataStore>,
}

impl DataStoreService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            automatic_retry: true,
            datastores: HashMap::new(),
            ordered_datastores: HashMap::new(),
        }
    }

    pub fn get_data_store(&mut self, name: &str, scope: Option<&str>) -> &mut GlobalDataStore {
        let scope = scope.unwrap_or("global");
        let key = (name.to_string(), scope.to_string());
        self.datastores
            .entry(key)
            .or_insert_with(|| GlobalDataStore::new(name, scope))
    }

    pub fn get_global_data_store(&mut self) -> &mut GlobalDataStore {
        self.get_data_store("_Global", Some("global"))
    }

    pub fn get_ordered_data_store(
        &mut self,
        name: &str,
        scope: Option<&str>,
    ) -> &mut OrderedDataStore {
        let scope = scope.unwrap_or("global");
        let key = (name.to_string(), scope.to_string());
        self.ordered_datastores
            .entry(key)
            .or_insert_with(|| OrderedDataStore::new(name, scope))
    }

    pub fn list_data_stores_async(&self, prefix: &str) -> Vec<String> {
        let mut names: Vec<String> = self
            .datastores
            .keys()
            .map(|(n, _)| n.clone())
            .filter(|n| n.starts_with(prefix))
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

impl RobloxService for DataStoreService {
    fn service_name(&self) -> &'static str {
        "DataStoreService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "AutomaticRetry" => Some(PropertyValue::Bool(self.automatic_retry)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "AutomaticRetry" {
            if let Some(b) = value.as_bool() {
                self.automatic_retry = b;
                return true;
            }
        }
        false
    }
}

#[derive(Debug, Clone)]
pub struct MemoryStoreService {
    pub instance_id: InstanceId,
    sorted_maps: HashMap<String, BTreeMap<String, PropertyValue>>,
    queues: HashMap<String, VecDeque<PropertyValue>>,
    hash_maps: HashMap<String, HashMap<String, PropertyValue>>,
}

impl MemoryStoreService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            sorted_maps: HashMap::new(),
            queues: HashMap::new(),
            hash_maps: HashMap::new(),
        }
    }

    pub fn sorted_map_set(&mut self, map_name: &str, key: &str, value: PropertyValue) {
        self.sorted_maps
            .entry(map_name.to_string())
            .or_default()
            .insert(key.to_string(), value);
    }

    pub fn sorted_map_get(&self, map_name: &str, key: &str) -> Option<&PropertyValue> {
        self.sorted_maps.get(map_name)?.get(key)
    }

    pub fn sorted_map_get_range(&self, map_name: &str, count: usize) -> Vec<(String, PropertyValue)> {
        self.sorted_maps
            .get(map_name)
            .map(|m| {
                m.iter()
                    .take(count)
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn queue_add(&mut self, queue_name: &str, value: PropertyValue) {
        self.queues
            .entry(queue_name.to_string())
            .or_default()
            .push_back(value);
    }

    pub fn queue_read(&mut self, queue_name: &str, count: usize) -> Vec<PropertyValue> {
        let Some(q) = self.queues.get_mut(queue_name) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for _ in 0..count {
            if let Some(v) = q.pop_front() {
                out.push(v);
            } else {
                break;
            }
        }
        out
    }

    pub fn hash_map_set(&mut self, map_name: &str, key: &str, value: PropertyValue) {
        self.hash_maps
            .entry(map_name.to_string())
            .or_default()
            .insert(key.to_string(), value);
    }

    pub fn hash_map_get(&self, map_name: &str, key: &str) -> Option<&PropertyValue> {
        self.hash_maps.get(map_name)?.get(key)
    }
}

impl RobloxService for MemoryStoreService {
    fn service_name(&self) -> &'static str {
        "MemoryStoreService"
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

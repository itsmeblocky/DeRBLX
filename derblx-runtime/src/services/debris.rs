use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::types::{InstanceId, PropertyValue};

#[derive(Debug, Clone)]
pub struct DebrisEntry {
    pub instance_id: InstanceId,
    pub remaining_seconds: f64,
}

#[derive(Debug, Clone)]
pub struct Debris {
    pub instance_id: InstanceId,
    pub max_items: usize,
    scheduled: Vec<DebrisEntry>,
}

impl Debris {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            max_items: 1000,
            scheduled: Vec::new(),
        }
    }

    pub fn add_item(&mut self, target_id: InstanceId, lifetime: Option<f64>) {
        let lifetime = lifetime.unwrap_or(10.0).max(0.0);
        self.scheduled.push(DebrisEntry {
            instance_id: target_id,
            remaining_seconds: lifetime,
        });
    }

    pub fn scheduled_count(&self) -> usize {
        self.scheduled.len()
    }

    pub fn step_debris(&mut self, dt: f64, tree: &mut InstanceTree) -> Vec<InstanceId> {
        let mut destroyed = Vec::new();

        while self.scheduled.len() > self.max_items {
            let oldest = self.scheduled.remove(0);
            if tree.destroy(oldest.instance_id) {
                destroyed.push(oldest.instance_id);
            }
        }

        let mut remaining = Vec::with_capacity(self.scheduled.len());
        for mut item in self.scheduled.drain(..) {
            item.remaining_seconds -= dt;
            if item.remaining_seconds <= 0.0 {
                if tree.destroy(item.instance_id) {
                    destroyed.push(item.instance_id);
                }
            } else if tree.contains(item.instance_id) {
                remaining.push(item);
            }
        }
        self.scheduled = remaining;
        destroyed
    }
}

impl RobloxService for Debris {
    fn service_name(&self) -> &'static str {
        "Debris"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "MaxItems" => Some(PropertyValue::Int(self.max_items as i64)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "MaxItems" {
            if let Some(v) = value.as_i64() {
                self.max_items = v.max(1) as usize;
                return true;
            }
        }
        false
    }
}

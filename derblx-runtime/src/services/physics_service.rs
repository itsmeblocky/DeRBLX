use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::types::{InstanceId, PropertyValue};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct PhysicsService {
    pub instance_id: InstanceId,
    collision_groups: HashSet<String>,
    non_collidable_pairs: HashSet<(String, String)>,
    part_groups: HashMap<InstanceId, String>,
}

impl PhysicsService {
    pub const MAX_COLLISION_GROUPS: usize = 32;

    pub fn new(instance_id: InstanceId) -> Self {
        let mut collision_groups = HashSet::new();
        collision_groups.insert("Default".to_string());
        collision_groups.insert("StudioSelectable".to_string());
        Self {
            instance_id,
            collision_groups,
            non_collidable_pairs: HashSet::new(),
            part_groups: HashMap::new(),
        }
    }

    pub fn register_collision_group(&mut self, name: &str) -> Result<(), String> {
        if name.is_empty() {
            return Err("Collision group name cannot be empty".to_string());
        }
        if self.collision_groups.contains(name) {
            return Ok(());
        }
        if self.collision_groups.len() >= Self::MAX_COLLISION_GROUPS {
            return Err("Maximum number of collision groups (32) reached".to_string());
        }
        self.collision_groups.insert(name.to_string());
        Ok(())
    }

    pub fn unregister_collision_group(&mut self, name: &str) -> Result<(), String> {
        if name == "Default" || name == "StudioSelectable" {
            return Err(format!("Cannot unregister built-in collision group '{}'", name));
        }
        self.collision_groups.remove(name);
        self.non_collidable_pairs
            .retain(|(a, b)| a != name && b != name);
        for grp in self.part_groups.values_mut() {
            if grp == name {
                *grp = "Default".to_string();
            }
        }
        Ok(())
    }

    pub fn rename_collision_group(&mut self, from: &str, to: &str) -> Result<(), String> {
        if from == "Default" || from == "StudioSelectable" {
            return Err("Cannot rename built-in collision group".to_string());
        }
        if !self.collision_groups.remove(from) {
            return Err(format!("Collision group '{}' is not registered", from));
        }
        self.collision_groups.insert(to.to_string());
        for grp in self.part_groups.values_mut() {
            if grp == from {
                *grp = to.to_string();
            }
        }
        Ok(())
    }

    pub fn is_collision_group_registered(&self, name: &str) -> bool {
        self.collision_groups.contains(name)
    }

    pub fn get_registered_collision_groups(&self) -> Vec<String> {
        let mut v: Vec<String> = self.collision_groups.iter().cloned().collect();
        v.sort();
        v
    }

    pub fn get_max_collision_groups(&self) -> usize {
        Self::MAX_COLLISION_GROUPS
    }

    pub fn collision_group_set_collidable(
        &mut self,
        name1: &str,
        name2: &str,
        collidable: bool,
    ) -> Result<(), String> {
        if !self.collision_groups.contains(name1) || !self.collision_groups.contains(name2) {
            return Err("Both collision groups must be registered".to_string());
        }
        let pair = ordered_pair(name1, name2);
        if collidable {
            self.non_collidable_pairs.remove(&pair);
        } else {
            self.non_collidable_pairs.insert(pair);
        }
        Ok(())
    }

    pub fn collision_groups_are_collidable(&self, name1: &str, name2: &str) -> bool {
        let pair = ordered_pair(name1, name2);
        !self.non_collidable_pairs.contains(&pair)
    }

    pub fn set_part_collision_group(
        &mut self,
        tree: &mut InstanceTree,
        part_id: InstanceId,
        group_name: &str,
    ) -> Result<(), String> {
        if !self.collision_groups.contains(group_name) {
            return Err(format!("Collision group '{}' is not registered", group_name));
        }
        self.part_groups.insert(part_id, group_name.to_string());
        if let Some(inst) = tree.get_mut(part_id) {
            inst.set_property(
                "CollisionGroup",
                PropertyValue::String(group_name.to_string()),
            );
        }
        Ok(())
    }

    pub fn collision_group_contains_part(&self, group_name: &str, part_id: InstanceId) -> bool {
        self.part_groups
            .get(&part_id)
            .map(|g| g.as_str())
            .unwrap_or("Default")
            == group_name
    }
}

fn ordered_pair(a: &str, b: &str) -> (String, String) {
    if a <= b {
        (a.to_string(), b.to_string())
    } else {
        (b.to_string(), a.to_string())
    }
}

impl RobloxService for PhysicsService {
    fn service_name(&self) -> &'static str {
        "PhysicsService"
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

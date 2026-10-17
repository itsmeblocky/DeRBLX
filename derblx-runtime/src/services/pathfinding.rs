use crate::services::workspace::SimulatedPart;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{
    InstanceId, PathStatus, PathWaypoint, PathWaypointAction, PropertyValue, Vector3,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AgentParameters {
    pub agent_radius: f32,
    pub agent_height: f32,
    pub agent_can_jump: bool,
    pub agent_can_climb: bool,
    pub waypoint_spacing: f32,
    pub costs: HashMap<String, f32>,
}

impl Default for AgentParameters {
    fn default() -> Self {
        Self {
            agent_radius: 2.0,
            agent_height: 5.0,
            agent_can_jump: true,
            agent_can_climb: false,
            waypoint_spacing: 4.0,
            costs: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Path {
    pub agent_params: AgentParameters,
    pub status: PathStatus,
    waypoints: Vec<PathWaypoint>,
    pub blocked: RBXScriptSignal<usize>,
    pub unblocked: RBXScriptSignal<usize>,
}

impl Path {
    pub fn new(agent_params: AgentParameters) -> Self {
        Self {
            agent_params,
            status: PathStatus::NoPath,
            waypoints: Vec::new(),
            blocked: RBXScriptSignal::new("Blocked"),
            unblocked: RBXScriptSignal::new("Unblocked"),
        }
    }

    pub fn compute_async(
        &mut self,
        start: Vector3,
        finish: Vector3,
        obstacles: &[SimulatedPart],
    ) -> PathStatus {
        self.waypoints.clear();
        let spacing = self.agent_params.waypoint_spacing.max(0.5);
        let total_dist = start.distance(finish);

        if total_dist <= 1e-4 {
            self.waypoints.push(PathWaypoint {
                position: start,
                action: PathWaypointAction::Walk,
                label: "Start".to_string(),
            });
            self.status = PathStatus::Success;
            return self.status;
        }

        let steps = ((total_dist / spacing).ceil() as usize).max(1);
        for i in 0..=steps {
            let alpha = (i as f32) / (steps as f32);
            let mut pos = start.lerp(finish, alpha);
            let mut action = PathWaypointAction::Walk;

            for obs in obstacles {
                if !obs.can_collide {
                    continue;
                }
                let min = obs.aabb_min();
                let max = obs.aabb_max();
                let r = self.agent_params.agent_radius;
                if pos.x >= min.x - r
                    && pos.x <= max.x + r
                    && pos.z >= min.z - r
                    && pos.z <= max.z + r
                    && pos.y >= min.y
                    && pos.y <= max.y
                {
                    if self.agent_params.agent_can_jump && obs.size.y <= self.agent_params.agent_height * 1.5 {
                        pos.y = max.y + 0.5;
                        action = PathWaypointAction::Jump;
                    } else {
                        self.status = PathStatus::NoPath;
                        self.waypoints.clear();
                        return self.status;
                    }
                }
            }

            self.waypoints.push(PathWaypoint {
                position: pos,
                action,
                label: if i == 0 {
                    "Start".to_string()
                } else if i == steps {
                    "Finish".to_string()
                } else {
                    "Waypoint".to_string()
                },
            });
        }

        self.status = PathStatus::Success;
        self.status
    }

    pub fn get_waypoints(&self) -> &[PathWaypoint] {
        &self.waypoints
    }
}

#[derive(Debug, Clone)]
pub struct PathfindingService {
    pub instance_id: InstanceId,
    pub empty_cutoff: f32,
}

impl PathfindingService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            empty_cutoff: 0.0,
        }
    }

    pub fn create_path(&self, agent_params: Option<AgentParameters>) -> Path {
        Path::new(agent_params.unwrap_or_default())
    }

    pub fn find_path_async(
        &self,
        start: Vector3,
        finish: Vector3,
        obstacles: &[SimulatedPart],
    ) -> Path {
        let mut path = self.create_path(None);
        path.compute_async(start, finish, obstacles);
        path
    }
}

impl RobloxService for PathfindingService {
    fn service_name(&self) -> &'static str {
        "PathfindingService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "EmptyCutoff" => Some(PropertyValue::Float(self.empty_cutoff as f64)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "EmptyCutoff" {
            if let Some(f) = value.as_f32() {
                self.empty_cutoff = f;
                return true;
            }
        }
        false
    }
}

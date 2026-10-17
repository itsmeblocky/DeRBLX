use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{
    CFrame, Color3, InstanceId, Material, PartType, PropertyValue, RaycastFilterType,
    RaycastParams, RaycastResult, Vector3,
};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone)]
pub struct SimulatedPart {
    pub instance_id: InstanceId,
    pub name: String,
    pub position: Vector3,
    pub size: Vector3,
    pub velocity: Vector3,
    pub cframe: CFrame,
    pub anchored: bool,
    pub can_collide: bool,
    pub can_touch: bool,
    pub can_query: bool,
    pub transparency: f32,
    pub color: Color3,
    pub material: Material,
    pub shape: PartType,
    pub collision_group: String,
    pub touched: RBXScriptSignal<InstanceId>,
    pub touch_ended: RBXScriptSignal<InstanceId>,
}

impl SimulatedPart {
    pub fn new(instance_id: InstanceId, name: impl Into<String>) -> Self {
        Self {
            instance_id,
            name: name.into(),
            position: Vector3::new(0.0, 0.5, 0.0),
            size: Vector3::new(4.0, 1.0, 2.0),
            velocity: Vector3::ZERO,
            cframe: CFrame::new(0.0, 0.5, 0.0),
            anchored: false,
            can_collide: true,
            can_touch: true,
            can_query: true,
            transparency: 0.0,
            color: Color3::from_rgb(163, 162, 165),
            material: Material::Plastic,
            shape: PartType::Block,
            collision_group: "Default".to_string(),
            touched: RBXScriptSignal::new("Touched"),
            touch_ended: RBXScriptSignal::new("TouchEnded"),
        }
    }

    pub fn aabb_min(&self) -> Vector3 {
        self.position - (self.size * 0.5)
    }

    pub fn aabb_max(&self) -> Vector3 {
        self.position + (self.size * 0.5)
    }

    pub fn intersects(&self, other: &Self) -> bool {
        let a_min = self.aabb_min();
        let a_max = self.aabb_max();
        let b_min = other.aabb_min();
        let b_max = other.aabb_max();

        a_min.x <= b_max.x
            && a_max.x >= b_min.x
            && a_min.y <= b_max.y
            && a_max.y >= b_min.y
            && a_min.z <= b_max.z
            && a_max.z >= b_min.z
    }
}

#[derive(Debug, Clone)]
pub struct Workspace {
    pub instance_id: InstanceId,
    pub gravity: f32,
    pub fallen_parts_destroy_height: f32,
    pub current_camera: Option<InstanceId>,
    pub distributed_game_time: f64,
    pub streaming_enabled: bool,
    pub streaming_min_radius: i32,
    pub streaming_target_radius: i32,
    pub allow_third_party_sales: bool,
    pub global_wind: Vector3,
    pub air_density: f32,
    pub real_physics_fps: f64,
    pub parts: HashMap<InstanceId, SimulatedPart>,
    active_touches: HashSet<(InstanceId, InstanceId)>,
}

impl Workspace {
    pub fn new(instance_id: InstanceId, camera_id: Option<InstanceId>) -> Self {
        Self {
            instance_id,
            gravity: 196.2,
            fallen_parts_destroy_height: -500.0,
            current_camera: camera_id,
            distributed_game_time: 0.0,
            streaming_enabled: false,
            streaming_min_radius: 64,
            streaming_target_radius: 1024,
            allow_third_party_sales: false,
            global_wind: Vector3::ZERO,
            air_density: 0.0012,
            real_physics_fps: 60.0,
            parts: HashMap::new(),
            active_touches: HashSet::new(),
        }
    }

    pub fn register_part(&mut self, part: SimulatedPart) {
        self.parts.insert(part.instance_id, part);
    }

    pub fn unregister_part(&mut self, instance_id: InstanceId) {
        self.parts.remove(&instance_id);
        self.active_touches
            .retain(|(a, b)| *a != instance_id && *b != instance_id);
    }

    pub fn sync_from_tree(&mut self, tree: &InstanceTree) {
        let descendants = tree.get_descendants(self.instance_id);
        for id in descendants {
            if tree.is_a(id, "BasePart") {
                if let Some(inst) = tree.get(id) {
                    let entry = self
                        .parts
                        .entry(id)
                        .or_insert_with(|| SimulatedPart::new(id, inst.name.clone()));
                    entry.name = inst.name.clone();
                    if let Some(pos) = inst.get_property("Position").and_then(|v| v.as_vector3()) {
                        entry.position = pos;
                    }
                    if let Some(sz) = inst.get_property("Size").and_then(|v| v.as_vector3()) {
                        entry.size = sz;
                    }
                    if let Some(vel) = inst.get_property("Velocity").and_then(|v| v.as_vector3()) {
                        entry.velocity = vel;
                    }
                    if let Some(cf) = inst.get_property("CFrame").and_then(|v| v.as_cframe()) {
                        entry.cframe = cf;
                    }
                    if let Some(anc) = inst.get_property("Anchored").and_then(|v| v.as_bool()) {
                        entry.anchored = anc;
                    }
                    if let Some(cc) = inst.get_property("CanCollide").and_then(|v| v.as_bool()) {
                        entry.can_collide = cc;
                    }
                    if let Some(ct) = inst.get_property("CanTouch").and_then(|v| v.as_bool()) {
                        entry.can_touch = ct;
                    }
                    if let Some(cq) = inst.get_property("CanQuery").and_then(|v| v.as_bool()) {
                        entry.can_query = cq;
                    }
                    if let Some(cg) = inst.get_property("CollisionGroup").and_then(|v| {
                        v.as_str().map(|s| s.to_string())
                    }) {
                        entry.collision_group = cg;
                    }
                }
            }
        }
    }

    pub fn step_physics(&mut self, dt: f64, tree: &mut InstanceTree) -> Vec<InstanceId> {
        let dt_f32 = dt as f32;
        self.distributed_game_time += dt;
        if dt > 1e-6 {
            self.real_physics_fps = 1.0 / dt;
        }

        self.sync_from_tree(tree);

        let mut fallen_to_destroy = Vec::new();
        let anchored_parts: Vec<SimulatedPart> = self
            .parts
            .values()
            .filter(|p| p.anchored && p.can_collide)
            .cloned()
            .collect();

        for part in self.parts.values_mut() {
            if !part.anchored {
                part.velocity.y -= self.gravity * dt_f32;
                part.position = part.position + (part.velocity * dt_f32);
                part.cframe.position = part.position;

                // Resolve floor/anchored AABB support collision along Y axis
                if part.can_collide {
                    for floor in &anchored_parts {
                        if floor.instance_id != part.instance_id && part.intersects(floor) {
                            let floor_top = floor.aabb_max().y;
                            let half_h = part.size.y * 0.5;
                            if part.velocity.y < 0.0 && part.position.y >= floor.position.y {
                                part.position.y = floor_top + half_h;
                                part.cframe.position.y = part.position.y;
                                part.velocity.y = 0.0;
                            }
                        }
                    }
                }

                if part.position.y < self.fallen_parts_destroy_height {
                    fallen_to_destroy.push(part.instance_id);
                }

                if let Some(inst) = tree.get_mut(part.instance_id) {
                    inst.set_property("Position", PropertyValue::Vector3(part.position));
                    inst.set_property("Velocity", PropertyValue::Vector3(part.velocity));
                    inst.set_property("CFrame", PropertyValue::CFrame(part.cframe));
                }
            }
        }

        // Detect Touched and TouchEnded pairs
        let part_list: Vec<SimulatedPart> = self.parts.values().cloned().collect();
        let mut current_touches = HashSet::new();

        for i in 0..part_list.len() {
            for j in (i + 1)..part_list.len() {
                let a = &part_list[i];
                let b = &part_list[j];
                if (!a.anchored || !b.anchored) && a.can_touch && b.can_touch && a.intersects(b) {
                    let pair = if a.instance_id < b.instance_id {
                        (a.instance_id, b.instance_id)
                    } else {
                        (b.instance_id, a.instance_id)
                    };
                    current_touches.insert(pair);
                    if !self.active_touches.contains(&pair) {
                        a.touched.fire(b.instance_id);
                        b.touched.fire(a.instance_id);
                    }
                }
            }
        }

        for old_pair in &self.active_touches {
            if !current_touches.contains(old_pair) {
                if let Some(pa) = self.parts.get(&old_pair.0) {
                    pa.touch_ended.fire(old_pair.1);
                }
                if let Some(pb) = self.parts.get(&old_pair.1) {
                    pb.touch_ended.fire(old_pair.0);
                }
            }
        }
        self.active_touches = current_touches;

        for &id in &fallen_to_destroy {
            self.unregister_part(id);
            tree.destroy(id);
        }

        fallen_to_destroy
    }

    pub fn raycast(
        &self,
        origin: Vector3,
        direction: Vector3,
        params: &RaycastParams,
    ) -> Option<RaycastResult> {
        let max_dist = direction.magnitude();
        if max_dist <= 1e-6 {
            return None;
        }
        let dir_unit = direction.unit();
        let mut closest: Option<RaycastResult> = None;

        for part in self.parts.values() {
            if !part.can_query {
                continue;
            }
            if params.respect_can_collide && !part.can_collide {
                continue;
            }
            let in_filter = params
                .filter_descendants_instances
                .contains(&part.instance_id);
            match params.filter_type {
                RaycastFilterType::Exclude if in_filter => continue,
                RaycastFilterType::Include if !in_filter => continue,
                _ => {}
            }

            if let Some((dist, normal)) =
                ray_intersect_aabb(origin, dir_unit, max_dist, part.aabb_min(), part.aabb_max())
            {
                let is_closer = closest.as_ref().map(|c| dist < c.distance).unwrap_or(true);
                if is_closer {
                    closest = Some(RaycastResult {
                        instance_id: part.instance_id,
                        position: origin + (dir_unit * dist),
                        normal,
                        distance: dist,
                        material: part.material,
                    });
                }
            }
        }

        closest
    }

    pub fn blockcast(
        &self,
        cframe: CFrame,
        size: Vector3,
        direction: Vector3,
        params: &RaycastParams,
    ) -> Option<RaycastResult> {
        let _ = size;
        self.raycast(cframe.position, direction, params)
    }

    pub fn spherecast(
        &self,
        position: Vector3,
        radius: f32,
        direction: Vector3,
        params: &RaycastParams,
    ) -> Option<RaycastResult> {
        let _ = radius;
        self.raycast(position, direction, params)
    }

    pub fn get_part_bounds_in_box(&self, cframe: CFrame, size: Vector3) -> Vec<InstanceId> {
        let half = size * 0.5;
        let box_min = cframe.position - half;
        let box_max = cframe.position + half;
        self.parts
            .values()
            .filter(|p| {
                p.can_query && {
                    let p_min = p.aabb_min();
                    let p_max = p.aabb_max();
                    p_min.x <= box_max.x
                        && p_max.x >= box_min.x
                        && p_min.y <= box_max.y
                        && p_max.y >= box_min.y
                        && p_min.z <= box_max.z
                        && p_max.z >= box_min.z
                }
            })
            .map(|p| p.instance_id)
            .collect()
    }

    pub fn get_part_bounds_in_radius(&self, position: Vector3, radius: f32) -> Vec<InstanceId> {
        self.parts
            .values()
            .filter(|p| p.can_query && p.position.distance(position) <= radius + p.size.magnitude() * 0.5)
            .map(|p| p.instance_id)
            .collect()
    }

    pub fn get_parts_in_part(&self, part_id: InstanceId) -> Vec<InstanceId> {
        let Some(target) = self.parts.get(&part_id) else {
            return Vec::new();
        };
        self.parts
            .values()
            .filter(|p| p.instance_id != part_id && p.can_query && p.intersects(target))
            .map(|p| p.instance_id)
            .collect()
    }

    pub fn get_real_physics_fps(&self) -> f64 {
        self.real_physics_fps
    }

    pub fn get_server_time_now(&self) -> f64 {
        self.distributed_game_time
    }
}

fn ray_intersect_aabb(
    origin: Vector3,
    dir: Vector3,
    max_dist: f32,
    min: Vector3,
    max: Vector3,
) -> Option<(f32, Vector3)> {
    let mut tmin = 0.0f32;
    let mut tmax = max_dist;
    let mut normal = Vector3::Y_AXIS;

    let axes = [
        (origin.x, dir.x, min.x, max.x, Vector3::X_AXIS),
        (origin.y, dir.y, min.y, max.y, Vector3::Y_AXIS),
        (origin.z, dir.z, min.z, max.z, Vector3::Z_AXIS),
    ];

    for (o, d, bmin, bmax, axis_n) in axes {
        if d.abs() < 1e-6 {
            if o < bmin || o > bmax {
                return None;
            }
        } else {
            let inv_d = 1.0 / d;
            let mut t1 = (bmin - o) * inv_d;
            let mut t2 = (bmax - o) * inv_d;
            let mut n = -axis_n;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
                n = axis_n;
            }
            if t1 > tmin {
                tmin = t1;
                normal = n;
            }
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }

    if tmin <= max_dist && tmax >= 0.0 {
        Some((tmin.max(0.0), normal))
    } else {
        None
    }
}

impl RobloxService for Workspace {
    fn service_name(&self) -> &'static str {
        "Workspace"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "Gravity" => Some(PropertyValue::Float(self.gravity as f64)),
            "FallenPartsDestroyHeight" => {
                Some(PropertyValue::Float(self.fallen_parts_destroy_height as f64))
            }
            "DistributedGameTime" => Some(PropertyValue::Float(self.distributed_game_time)),
            "StreamingEnabled" => Some(PropertyValue::Bool(self.streaming_enabled)),
            "StreamingMinRadius" => Some(PropertyValue::Int(self.streaming_min_radius as i64)),
            "StreamingTargetRadius" => {
                Some(PropertyValue::Int(self.streaming_target_radius as i64))
            }
            "AllowThirdPartySales" => Some(PropertyValue::Bool(self.allow_third_party_sales)),
            "GlobalWind" => Some(PropertyValue::Vector3(self.global_wind)),
            "AirDensity" => Some(PropertyValue::Float(self.air_density as f64)),
            "CurrentCamera" => Some(PropertyValue::InstanceRef(self.current_camera)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        match prop {
            "Gravity" => {
                if let Some(v) = value.as_f32() {
                    self.gravity = v;
                    return true;
                }
            }
            "FallenPartsDestroyHeight" => {
                if let Some(v) = value.as_f32() {
                    self.fallen_parts_destroy_height = v;
                    return true;
                }
            }
            "StreamingEnabled" => {
                if let Some(b) = value.as_bool() {
                    self.streaming_enabled = b;
                    return true;
                }
            }
            "AllowThirdPartySales" => {
                if let Some(b) = value.as_bool() {
                    self.allow_third_party_sales = b;
                    return true;
                }
            }
            "GlobalWind" => {
                if let Some(v) = value.as_vector3() {
                    self.global_wind = v;
                    return true;
                }
            }
            "AirDensity" => {
                if let Some(v) = value.as_f32() {
                    self.air_density = v;
                    return true;
                }
            }
            _ => {}
        }
        false
    }
}

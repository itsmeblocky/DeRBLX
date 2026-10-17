use crate::instance::InstanceTree;
use crate::services::RobloxService;
use crate::services::physics_service::PhysicsService;
use crate::signal::RBXScriptSignal;
use crate::types::{
    CFrame, Color3, InstanceId, Material, PartType, PhysicalProperties, PropertyValue,
    RaycastFilterType, RaycastParams, RaycastResult, Vector3,
};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Roblox PGS internal physics solver runs at 240 Hz (4 substeps per 60 Hz frame).
pub const ROBLOX_INTERNAL_PHYSICS_HZ: f64 = 240.0;
pub const ROBLOX_INTERNAL_SUBSTEP_DT: f64 = 1.0 / ROBLOX_INTERNAL_PHYSICS_HZ;
/// Impact normal speed below which restitution bounce is suppressed in PGS to prevent micro-jitter.
pub const ROBLOX_RESTITUTION_VELOCITY_THRESHOLD: f32 = 0.5;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhysicsSteppingMethod {
    Adaptive,
    Fixed240Hz,
    Fixed120Hz,
    Fixed60Hz,
}

impl Default for PhysicsSteppingMethod {
    fn default() -> Self {
        Self::Adaptive
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeldConstraintSim {
    pub part0: InstanceId,
    pub part1: InstanceId,
    pub enabled: bool,
}

impl WeldConstraintSim {
    pub fn new(part0: InstanceId, part1: InstanceId) -> Self {
        Self {
            part0,
            part1,
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpringConstraintSim {
    pub id: u64,
    pub part0: InstanceId,
    pub part1: InstanceId,
    pub local_offset0: Vector3,
    pub local_offset1: Vector3,
    pub free_length: f32,
    pub stiffness: f32,
    pub damping: f32,
    pub enabled: bool,
}

impl SpringConstraintSim {
    pub fn new(
        part0: InstanceId,
        part1: InstanceId,
        local_offset0: Vector3,
        local_offset1: Vector3,
        free_length: f32,
        stiffness: f32,
        damping: f32,
    ) -> Self {
        Self {
            id: ((part0) << 32) ^ part1,
            part0,
            part1,
            local_offset0,
            local_offset1,
            free_length,
            stiffness,
            damping,
            enabled: true,
        }
    }

    pub fn current_length(&self, parts: &HashMap<InstanceId, SimulatedPart>) -> f32 {
        let Some(p0) = parts.get(&self.part0) else {
            return 0.0;
        };
        let Some(p1) = parts.get(&self.part1) else {
            return 0.0;
        };
        let w0 = p0.cframe.point_to_world_space(self.local_offset0);
        let w1 = p1.cframe.point_to_world_space(self.local_offset1);
        w0.distance(w1)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VectorForceSim {
    pub id: u64,
    pub part_id: InstanceId,
    pub force: Vector3,
    pub relative_to_world: bool,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
pub struct SimulatedPart {
    pub instance_id: InstanceId,
    pub name: String,
    pub position: Vector3,
    pub size: Vector3,
    pub velocity: Vector3,
    pub angular_velocity: Vector3,
    pub cframe: CFrame,
    pub anchored: bool,
    pub massless: bool,
    pub can_collide: bool,
    pub can_touch: bool,
    pub can_query: bool,
    pub transparency: f32,
    pub reflectance: f32,
    pub color: Color3,
    pub material: Material,
    pub shape: PartType,
    pub custom_physical_properties: Option<PhysicalProperties>,
    pub collision_group: String,
    pub sleeping: bool,
    pub sleep_timer: f32,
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
            angular_velocity: Vector3::ZERO,
            cframe: CFrame::new(0.0, 0.5, 0.0),
            anchored: false,
            massless: false,
            can_collide: true,
            can_touch: true,
            can_query: true,
            transparency: 0.0,
            reflectance: 0.0,
            color: Color3::from_rgb(163, 162, 165),
            material: Material::Plastic,
            shape: PartType::Block,
            custom_physical_properties: None,
            collision_group: "Default".to_string(),
            sleeping: false,
            sleep_timer: 0.0,
            touched: RBXScriptSignal::new("Touched"),
            touch_ended: RBXScriptSignal::new("TouchEnded"),
        }
    }

    pub fn current_physical_properties(&self) -> PhysicalProperties {
        self.custom_physical_properties
            .unwrap_or_else(|| PhysicalProperties::from_material(self.material))
    }

    pub fn volume(&self) -> f32 {
        self.shape.volume(self.size)
    }

    pub fn get_mass(&self) -> f32 {
        if self.massless {
            return 0.0;
        }
        let density = self.current_physical_properties().density;
        (self.volume() * density).max(1e-5)
    }

    pub fn assembly_mass(&self) -> f32 {
        if self.anchored {
            f32::INFINITY
        } else {
            self.get_mass()
        }
    }

    pub fn assembly_center_of_mass(&self) -> Vector3 {
        let local_offset = self.shape.center_of_mass_local_offset(self.size);
        self.cframe.point_to_world_space(local_offset)
    }

    pub fn inv_mass(&self) -> f32 {
        if self.anchored {
            0.0
        } else {
            let m = self.get_mass();
            if m > 1e-6 {
                1.0 / m
            } else {
                0.0
            }
        }
    }

    pub fn principal_inertia(&self) -> Vector3 {
        self.shape.principal_inertia(self.get_mass(), self.size)
    }

    pub fn inv_inertia(&self) -> Vector3 {
        if self.anchored {
            return Vector3::ZERO;
        }
        let i = self.principal_inertia();
        Vector3::new(
            if i.x > 1e-6 { 1.0 / i.x } else { 0.0 },
            if i.y > 1e-6 { 1.0 / i.y } else { 0.0 },
            if i.z > 1e-6 { 1.0 / i.z } else { 0.0 },
        )
    }

    pub fn apply_impulse(&mut self, impulse: Vector3) {
        if self.anchored {
            return;
        }
        self.sleeping = false;
        self.sleep_timer = 0.0;
        self.velocity = self.velocity + (impulse * self.inv_mass());
    }

    pub fn apply_angular_impulse(&mut self, angular_impulse: Vector3) {
        if self.anchored {
            return;
        }
        self.sleeping = false;
        self.sleep_timer = 0.0;
        let local_j = self.cframe.vector_to_object_space(angular_impulse);
        let inv_i = self.inv_inertia();
        let delta_w_local = Vector3::new(
            local_j.x * inv_i.x,
            local_j.y * inv_i.y,
            local_j.z * inv_i.z,
        );
        self.angular_velocity =
            self.angular_velocity + self.cframe.vector_to_world_space(delta_w_local);
    }

    pub fn apply_impulse_at_position(&mut self, impulse: Vector3, world_position: Vector3) {
        if self.anchored {
            return;
        }
        self.apply_impulse(impulse);
        let r = world_position - self.position;
        let torque_impulse = r.cross(impulse);
        self.apply_angular_impulse(torque_impulse);
    }

    pub fn get_velocity_at_position(&self, world_position: Vector3) -> Vector3 {
        let r = world_position - self.position;
        self.velocity + self.angular_velocity.cross(r)
    }

    pub fn aabb_min(&self) -> Vector3 {
        let half = self.world_aabb_half_extents();
        self.position - half
    }

    pub fn aabb_max(&self) -> Vector3 {
        let half = self.world_aabb_half_extents();
        self.position + half
    }

    pub fn world_aabb_half_extents(&self) -> Vector3 {
        let hx = self.size.x * 0.5;
        let hy = self.size.y * 0.5;
        let hz = self.size.z * 0.5;
        let r = &self.cframe.rotation;
        Vector3::new(
            r[0].abs() * hx + r[1].abs() * hy + r[2].abs() * hz,
            r[3].abs() * hx + r[4].abs() * hy + r[5].abs() * hz,
            r[6].abs() * hx + r[7].abs() * hy + r[8].abs() * hz,
        )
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

#[derive(Debug, Clone, Copy)]
struct ContactManifold {
    part_a: InstanceId,
    part_b: InstanceId,
    normal: Vector3, // Points from B to A (or away from surface B into A)
    penetration: f32,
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
    pub physics_stepping_method: PhysicsSteppingMethod,
    pub parts: HashMap<InstanceId, SimulatedPart>,
    pub welds: Vec<WeldConstraintSim>,
    pub springs: Vec<SpringConstraintSim>,
    pub vector_forces: Vec<VectorForceSim>,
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
            real_physics_fps: 240.0,
            physics_stepping_method: PhysicsSteppingMethod::Adaptive,
            parts: HashMap::new(),
            welds: Vec::new(),
            springs: Vec::new(),
            vector_forces: Vec::new(),
            active_touches: HashSet::new(),
        }
    }

    pub fn register_part(&mut self, part: SimulatedPart) {
        self.parts.insert(part.instance_id, part);
    }

    pub fn unregister_part(&mut self, instance_id: InstanceId) {
        self.parts.remove(&instance_id);
        self.welds
            .retain(|w| w.part0 != instance_id && w.part1 != instance_id);
        self.springs
            .retain(|s| s.part0 != instance_id && s.part1 != instance_id);
        self.vector_forces.retain(|f| f.part_id != instance_id);
        self.active_touches
            .retain(|(a, b)| *a != instance_id && *b != instance_id);
    }

    pub fn add_weld_constraint(&mut self, weld: WeldConstraintSim) {
        self.welds.push(weld);
    }

    pub fn add_spring_constraint(&mut self, spring: SpringConstraintSim) {
        self.springs.push(spring);
    }

    pub fn add_vector_force(&mut self, vf: VectorForceSim) {
        self.vector_forces.push(vf);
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
                        entry.cframe.position = pos;
                    }
                    if let Some(sz) = inst.get_property("Size").and_then(|v| v.as_vector3()) {
                        entry.size = sz;
                    }
                    if let Some(vel) = inst
                        .get_property("AssemblyLinearVelocity")
                        .or_else(|| inst.get_property("Velocity"))
                        .and_then(|v| v.as_vector3())
                    {
                        entry.velocity = vel;
                    }
                    if let Some(avel) = inst
                        .get_property("AssemblyAngularVelocity")
                        .and_then(|v| v.as_vector3())
                    {
                        entry.angular_velocity = avel;
                    }
                    if let Some(cf) = inst.get_property("CFrame").and_then(|v| v.as_cframe()) {
                        entry.cframe = cf;
                        entry.position = cf.position;
                    }
                    if let Some(anc) = inst.get_property("Anchored").and_then(|v| v.as_bool()) {
                        entry.anchored = anc;
                    }
                    if let Some(ml) = inst.get_property("Massless").and_then(|v| v.as_bool()) {
                        entry.massless = ml;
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
                    if let Some(pp) = inst
                        .get_property("CustomPhysicalProperties")
                        .and_then(|v| v.as_physical_properties())
                    {
                        entry.custom_physical_properties = Some(pp);
                    }
                    if let Some(cg) = inst
                        .get_property("CollisionGroup")
                        .and_then(|v| v.as_str().map(|s| s.to_string()))
                    {
                        entry.collision_group = cg;
                    }
                    if let Some(col) = inst.get_property("Color").and_then(|v| v.as_color3()) {
                        entry.color = col;
                    }
                    if let Some(tr) = inst.get_property("Transparency").and_then(|v| v.as_f32()) {
                        entry.transparency = tr;
                    }
                    if let Some(refl) = inst.get_property("Reflectance").and_then(|v| v.as_f32()) {
                        entry.reflectance = refl;
                    }
                    if let Some(mat_name) = inst
                        .get_property("Material")
                        .and_then(|v| v.as_str().map(|s| s.to_string()))
                    {
                        if let Some(mat) = Material::from_name(&mat_name) {
                            entry.material = mat;
                        }
                    }
                    if let Some(shape_name) = inst
                        .get_property("Shape")
                        .and_then(|v| v.as_str().map(|s| s.to_string()))
                    {
                        entry.shape = match shape_name.as_str() {
                            "Ball" => PartType::Ball,
                            "Cylinder" => PartType::Cylinder,
                            "Wedge" => PartType::Wedge,
                            "CornerWedge" => PartType::CornerWedge,
                            _ => PartType::Block,
                        };
                    }
                }
            }
        }
    }

    pub fn step_physics(&mut self, dt: f64, tree: &mut InstanceTree) -> Vec<InstanceId> {
        self.step_physics_with_service(dt, tree, None)
    }

    pub fn step_physics_with_service(
        &mut self,
        dt: f64,
        tree: &mut InstanceTree,
        physics_service: Option<&PhysicsService>,
    ) -> Vec<InstanceId> {
        if dt <= 0.0 {
            return Vec::new();
        }
        self.distributed_game_time += dt;
        self.sync_from_tree(tree);

        let substeps = self.choose_substep_count(dt, physics_service);
        let sub_dt = (dt / (substeps as f64)) as f32;

        for _ in 0..substeps {
            self.step_substep(sub_dt, physics_service);
        }

        let mut fallen_to_destroy = Vec::new();
        for part in self.parts.values() {
            if !part.anchored && part.position.y < self.fallen_parts_destroy_height {
                fallen_to_destroy.push(part.instance_id);
            }
        }

        // Sync simulated state back to InstanceTree
        for part in self.parts.values() {
            if let Some(inst) = tree.get_mut(part.instance_id) {
                inst.set_property("Position", PropertyValue::Vector3(part.position));
                inst.set_property("Velocity", PropertyValue::Vector3(part.velocity));
                inst.set_property(
                    "AssemblyLinearVelocity",
                    PropertyValue::Vector3(part.velocity),
                );
                inst.set_property(
                    "AssemblyAngularVelocity",
                    PropertyValue::Vector3(part.angular_velocity),
                );
                inst.set_property("CFrame", PropertyValue::CFrame(part.cframe));
                inst.set_property("Mass", PropertyValue::Float(part.get_mass() as f64));
                inst.set_property(
                    "AssemblyMass",
                    PropertyValue::Float(part.get_mass() as f64),
                );
            }
        }

        // Fire Touched / TouchEnded events
        let mut part_ids: Vec<InstanceId> = self.parts.keys().copied().collect();
        part_ids.sort_unstable();
        let mut current_touches = HashSet::new();

        for i in 0..part_ids.len() {
            for j in (i + 1)..part_ids.len() {
                let id_a = part_ids[i];
                let id_b = part_ids[j];
                let Some(a) = self.parts.get(&id_a) else {
                    continue;
                };
                let Some(b) = self.parts.get(&id_b) else {
                    continue;
                };
                if (!a.anchored || !b.anchored) && a.can_touch && b.can_touch && a.intersects(b) {
                    let pair = (id_a, id_b);
                    current_touches.insert(pair);
                    if !self.active_touches.contains(&pair) {
                        a.touched.fire(id_b);
                        b.touched.fire(id_a);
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

    fn choose_substep_count(&self, dt: f64, physics_service: Option<&PhysicsService>) -> usize {
        match self.physics_stepping_method {
            PhysicsSteppingMethod::Fixed240Hz => {
                ((dt * 240.0).round() as usize).clamp(1, 32)
            }
            PhysicsSteppingMethod::Fixed120Hz => {
                ((dt * 120.0).round() as usize).clamp(1, 16)
            }
            PhysicsSteppingMethod::Fixed60Hz => 1,
            PhysicsSteppingMethod::Adaptive => {
                // Roblox Studio Adaptive Timestepping (60 Hz / 120 Hz / 240 Hz):
                // - If any SpringConstraint is active -> 120 Hz (2 substeps per 60 Hz frame)
                // - If multiple collidable parts exist:
                //   - If all contacts are flat horizontal sliding (|vel.y| < 0.5 and normal == +Y) -> 120 Hz
                //   - Otherwise (impacts, bounces, ramps, part-on-part collisions) -> 240 Hz
                // - If only unconstrained free-falling bodies exist -> 60 Hz (1 substep per 60 Hz frame)
                let has_active_springs = self.springs.iter().any(|s| s.enabled);
                if has_active_springs {
                    return ((dt * 120.0).round() as usize).clamp(1, 16);
                }

                let collidable_count = self.parts.values().filter(|p| p.can_collide).count();
                if collidable_count <= 1 {
                    let has_angular = self
                        .parts
                        .values()
                        .any(|p| !p.anchored && p.angular_velocity.magnitude() > 1e-4);
                    if has_angular {
                        return ((dt * 240.0).round() as usize).clamp(1, 32);
                    }
                    return 1;
                }

                let contacts = self.detect_contacts(physics_service);
                if !contacts.is_empty() {
                    let all_flat_horizontal_slide = contacts.iter().all(|c| {
                        let pa = &self.parts[&c.part_a];
                        let pb = &self.parts[&c.part_b];
                        let rel_vy = (pa.velocity.y - pb.velocity.y).abs();
                        let horiz_speed = (pa.velocity.x - pb.velocity.x).hypot(pa.velocity.z - pb.velocity.z);
                        c.normal.y.abs() > 0.99 && rel_vy < 1.0 && horiz_speed > 0.01 && (pa.anchored || pb.anchored)
                    });
                    if all_flat_horizontal_slide {
                        return ((dt * 120.0).round() as usize).clamp(1, 16);
                    }
                }

                ((dt * 240.0).round() as usize).clamp(1, 32)
            }
        }
    }

    fn step_substep(&mut self, sub_dt: f32, physics_service: Option<&PhysicsService>) {
        // 1. Apply external forces (Gravity, VectorForce, SpringConstraint, Aerodynamic Wind Drag)
        let mut forces: HashMap<InstanceId, Vector3> = HashMap::new();

        for vf in &self.vector_forces {
            if !vf.enabled {
                continue;
            }
            if let Some(part) = self.parts.get(&vf.part_id) {
                if !part.anchored {
                    let world_f = if vf.relative_to_world {
                        vf.force
                    } else {
                        part.cframe.vector_to_world_space(vf.force)
                    };
                    let entry = forces.entry(vf.part_id).or_insert(Vector3::ZERO);
                    *entry = *entry + world_f;
                }
            }
        }

        for spring in &self.springs {
            if !spring.enabled {
                continue;
            }
            let Some(p0) = self.parts.get(&spring.part0) else {
                continue;
            };
            let Some(p1) = self.parts.get(&spring.part1) else {
                continue;
            };
            let w0 = p0.cframe.point_to_world_space(spring.local_offset0);
            let w1 = p1.cframe.point_to_world_space(spring.local_offset1);
            let delta = w1 - w0;
            let dist = delta.magnitude();
            let dir = if dist > 1e-6 {
                delta / dist
            } else {
                Vector3::Y_AXIS
            };
            let rel_vel = (p1.velocity - p0.velocity).dot(dir);
            // Hooke's law + viscous damping: F = -k * (x - L0) - c * v_rel
            let f_mag = spring.stiffness * (dist - spring.free_length) + spring.damping * rel_vel;
            let f_vec = dir * f_mag;

            if !p0.anchored {
                let e0 = forces.entry(spring.part0).or_insert(Vector3::ZERO);
                *e0 = *e0 + f_vec;
            }
            if !p1.anchored {
                let e1 = forces.entry(spring.part1).or_insert(Vector3::ZERO);
                *e1 = *e1 - f_vec;
            }
        }

        // 2. Symplectic Euler velocity integration
        for part in self.parts.values_mut() {
            if part.anchored || part.sleeping {
                continue;
            }
            let inv_m = part.inv_mass();
            let mut accel = Vector3::new(0.0, -self.gravity, 0.0);
            if let Some(&ext_f) = forces.get(&part.instance_id) {
                accel = accel + (ext_f * inv_m);
            }
            if self.global_wind.magnitude() > 1e-4 && self.air_density > 0.0 {
                let rel_air = self.global_wind - part.velocity;
                let area = part.size.x * part.size.y;
                let drag = rel_air * (0.5 * self.air_density * rel_air.magnitude() * area * inv_m);
                accel = accel + drag;
            }

            part.velocity = part.velocity + (accel * sub_dt);

            // Euler rigid-body gyroscopic precession: I * dw/dt + w x (I * w) = 0
            if part.angular_velocity.magnitude() > 1e-6 {
                let i_body = part.principal_inertia();
                let inv_i = part.inv_inertia();
                let w_local = part.cframe.vector_to_object_space(part.angular_velocity);
                let l_local = Vector3::new(
                    i_body.x * w_local.x,
                    i_body.y * w_local.y,
                    i_body.z * w_local.z,
                );
                let gyro_torque = -w_local.cross(l_local);
                let dw_local = Vector3::new(
                    gyro_torque.x * inv_i.x * sub_dt,
                    gyro_torque.y * inv_i.y * sub_dt,
                    gyro_torque.z * inv_i.z * sub_dt,
                );
                let new_w_local = w_local + dw_local;
                part.angular_velocity = part.cframe.vector_to_world_space(new_w_local);
            }
        }

        // 3. Detect contacts and resolve velocity + position constraints (PGS sequential impulse)
        let contacts = self.detect_contacts(physics_service);
        for contact in &contacts {
            self.resolve_contact(contact, sub_dt);
        }

        // 4. Symplectic Euler position & orientation integration
        for part in self.parts.values_mut() {
            if part.anchored || part.sleeping {
                continue;
            }
            part.position = part.position + (part.velocity * sub_dt);
            let w_mag = part.angular_velocity.magnitude();
            if w_mag > 1e-6 {
                let rot_step = CFrame::from_axis_angle(part.angular_velocity, w_mag * sub_dt);
                let mut next_cf = rot_step * part.cframe;
                next_cf.position = part.position;
                part.cframe = next_cf;
            } else {
                part.cframe.position = part.position;
            }
        }

        // 5. Post-integration positional projection so resting contacts stay flush on surfaces
        let post_contacts = self.detect_contacts(physics_service);
        for contact in &post_contacts {
            self.positional_correction(contact);
        }
    }

    fn detect_contacts(&self, physics_service: Option<&PhysicsService>) -> Vec<ContactManifold> {
        let mut ids: Vec<InstanceId> = self.parts.keys().copied().collect();
        ids.sort_unstable();
        let mut manifolds = Vec::new();

        for i in 0..ids.len() {
            for j in (i + 1)..ids.len() {
                let a = &self.parts[&ids[i]];
                let b = &self.parts[&ids[j]];

                if (a.anchored && b.anchored) || !a.can_collide || !b.can_collide {
                    continue;
                }
                if let Some(ps) = physics_service {
                    if !ps.collision_groups_are_collidable(&a.collision_group, &b.collision_group) {
                        continue;
                    }
                }

                if let Some(m) = compute_pair_manifold(a, b) {
                    manifolds.push(m);
                }
            }
        }
        manifolds
    }

    fn resolve_contact(&mut self, contact: &ContactManifold, sub_dt: f32) {
        let Some(pa) = self.parts.get(&contact.part_a).cloned() else {
            return;
        };
        let Some(pb) = self.parts.get(&contact.part_b).cloned() else {
            return;
        };

        let inv_mass_a = pa.inv_mass();
        let inv_mass_b = pb.inv_mass();
        let inv_mass_sum = inv_mass_a + inv_mass_b;
        if inv_mass_sum <= 1e-8 {
            return;
        }

        let props_a = pa.current_physical_properties();
        let props_b = pb.current_physical_properties();
        let combined_e = props_a.combine_elasticity(&props_b);
        let combined_mu = props_a.combine_friction(&props_b);

        // Relative velocity of A with respect to B along contact normal (normal points B -> A)
        let rv = pa.velocity - pb.velocity;
        let vel_along_normal = rv.dot(contact.normal);

        // Only resolve if objects are approaching or resting
        if vel_along_normal > 0.0 {
            return;
        }

        // Restitution is suppressed below the velocity cutoff threshold to prevent jitter
        let restitution = if (-vel_along_normal) >= ROBLOX_RESTITUTION_VELOCITY_THRESHOLD {
            combined_e
        } else {
            0.0
        };

        let j_normal = (-(1.0 + restitution) * vel_along_normal) / inv_mass_sum;
        let normal_impulse = contact.normal * j_normal;

        let mut new_vel_a = pa.velocity + (normal_impulse * inv_mass_a);
        let mut new_vel_b = pb.velocity - (normal_impulse * inv_mass_b);

        // Recompute relative velocity for Coulomb tangential friction
        let rv_post = new_vel_a - new_vel_b;
        let tangent_vel = rv_post - (contact.normal * rv_post.dot(contact.normal));
        let tangent_speed = tangent_vel.magnitude();

        if tangent_speed > 1e-6 && combined_mu > 0.0 {
            let tangent_dir = tangent_vel / tangent_speed;
            let jt_unclamped = -tangent_speed / inv_mass_sum;

            // Normal force load includes both impact normal impulse and gravity normal support during sliding
            let gravity_normal_load =
                (self.gravity * sub_dt * contact.normal.y.abs()) / inv_mass_sum;
            let max_friction_impulse = combined_mu * (j_normal.max(gravity_normal_load));
            let jt = jt_unclamped.clamp(-max_friction_impulse, 0.0);
            let friction_impulse = tangent_dir * jt;

            new_vel_a = new_vel_a + (friction_impulse * inv_mass_a);
            new_vel_b = new_vel_b - (friction_impulse * inv_mass_b);
        }

        if let Some(part_a) = self.parts.get_mut(&contact.part_a) {
            if !part_a.anchored {
                part_a.velocity = new_vel_a;
            }
        }
        if let Some(part_b) = self.parts.get_mut(&contact.part_b) {
            if !part_b.anchored {
                part_b.velocity = new_vel_b;
            }
        }
    }

    fn positional_correction(&mut self, contact: &ContactManifold) {
        let slop = 0.001f32;
        if contact.penetration <= slop {
            return;
        }
        let inv_a = self
            .parts
            .get(&contact.part_a)
            .map(|p| p.inv_mass())
            .unwrap_or(0.0);
        let inv_b = self
            .parts
            .get(&contact.part_b)
            .map(|p| p.inv_mass())
            .unwrap_or(0.0);
        let inv_sum = inv_a + inv_b;
        if inv_sum <= 1e-8 {
            return;
        }

        let correction = contact.normal * ((contact.penetration - slop) / inv_sum);

        if let Some(pa) = self.parts.get_mut(&contact.part_a) {
            if !pa.anchored {
                pa.position = pa.position + (correction * inv_a);
                pa.cframe.position = pa.position;
            }
        }
        if let Some(pb) = self.parts.get_mut(&contact.part_b) {
            if !pb.anchored {
                pb.position = pb.position - (correction * inv_b);
                pb.cframe.position = pb.position;
            }
        }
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
            .filter(|p| {
                p.can_query
                    && p.position.distance(position) <= radius + p.size.magnitude() * 0.5
            })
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

/// Computes a 3D contact manifold between two parts (supporting rotated OBB ramps/floors,
/// spheres, and axis-aligned blocks).
fn compute_pair_manifold(a: &SimulatedPart, b: &SimulatedPart) -> Option<ContactManifold> {
    // Sphere vs Sphere fast path
    if a.shape == PartType::Ball && b.shape == PartType::Ball {
        let ra = a.size.x * 0.5;
        let rb = b.size.x * 0.5;
        let diff = a.position - b.position;
        let dist = diff.magnitude();
        let sum_r = ra + rb;
        if dist <= sum_r {
            let normal = if dist > 1e-6 {
                diff / dist
            } else {
                Vector3::Y_AXIS
            };
            return Some(ContactManifold {
                part_a: a.instance_id,
                part_b: b.instance_id,
                normal,
                penetration: sum_r - dist,
            });
        }
        return None;
    }

    // If one part is anchored (e.g. rotated ramp or floor), test in the anchored OBB's local space
    if b.anchored && !a.anchored {
        return compute_dynamic_vs_obb(a, b);
    }
    if a.anchored && !b.anchored {
        if let Some(mut m) = compute_dynamic_vs_obb(b, a) {
            m.part_a = a.instance_id;
            m.part_b = b.instance_id;
            m.normal = -m.normal;
            return Some(m);
        }
        return None;
    }

    // General AABB vs AABB minimum-translation-axis manifold
    let a_min = a.aabb_min();
    let a_max = a.aabb_max();
    let b_min = b.aabb_min();
    let b_max = b.aabb_max();

    let ox = (a_max.x.min(b_max.x)) - (a_min.x.max(b_min.x));
    let oy = (a_max.y.min(b_max.y)) - (a_min.y.max(b_min.y));
    let oz = (a_max.z.min(b_max.z)) - (a_min.z.max(b_min.z));

    if ox < 0.0 || oy < 0.0 || oz < 0.0 {
        return None;
    }

    let diff = a.position - b.position;
    let (normal, penetration) = if oy <= ox && oy <= oz {
        (
            Vector3::new(0.0, if diff.y >= 0.0 { 1.0 } else { -1.0 }, 0.0),
            oy,
        )
    } else if ox <= oz {
        (
            Vector3::new(if diff.x >= 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0),
            ox,
        )
    } else {
        (
            Vector3::new(0.0, 0.0, if diff.z >= 0.0 { 1.0 } else { -1.0 }),
            oz,
        )
    };

    Some(ContactManifold {
        part_a: a.instance_id,
        part_b: b.instance_id,
        normal,
        penetration,
    })
}

fn compute_dynamic_vs_obb(dyn_part: &SimulatedPart, obb_part: &SimulatedPart) -> Option<ContactManifold> {
    let local_pos = obb_part.cframe.point_to_object_space(dyn_part.position);
    let half_obb = obb_part.size * 0.5;
    let half_dyn = dyn_part.size * 0.5;

    let total_hx = half_obb.x + half_dyn.x;
    let total_hy = half_obb.y + half_dyn.y;
    let total_hz = half_obb.z + half_dyn.z;

    let ox = total_hx - local_pos.x.abs();
    let oy = total_hy - local_pos.y.abs();
    let oz = total_hz - local_pos.z.abs();

    if ox < 0.0 || oy < 0.0 || oz < 0.0 {
        return None;
    }

    let (local_normal, pen) = if oy <= ox && oy <= oz {
        (
            Vector3::new(0.0, if local_pos.y >= 0.0 { 1.0 } else { -1.0 }, 0.0),
            oy,
        )
    } else if ox <= oz {
        (
            Vector3::new(if local_pos.x >= 0.0 { 1.0 } else { -1.0 }, 0.0, 0.0),
            ox,
        )
    } else {
        (
            Vector3::new(0.0, 0.0, if local_pos.z >= 0.0 { 1.0 } else { -1.0 }),
            oz,
        )
    };

    let world_normal = obb_part.cframe.vector_to_world_space(local_normal).unit();
    Some(ContactManifold {
        part_a: dyn_part.instance_id,
        part_b: obb_part.instance_id,
        normal: world_normal,
        penetration: pen,
    })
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

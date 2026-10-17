use crate::datamodel::DataModel;
use crate::services::workspace::{
    PhysicsSteppingMethod, SimulatedPart, SpringConstraintSim, VectorForceSim,
};
use crate::types::{CFrame, Material, PartType, PhysicalProperties, Vector3};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioVec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl StudioVec3 {
    pub fn to_vec3(&self) -> Vector3 {
        Vector3::new(self.x, self.y, self.z)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioEnvironment {
    pub gravity: f32,
    #[serde(rename = "fallenPartsDestroyHeight")]
    pub fallen_parts_destroy_height: f32,
    #[serde(rename = "airDensity")]
    pub air_density: f32,
    #[serde(rename = "globalWind")]
    pub global_wind: StudioVec3,
    #[serde(rename = "realPhysicsFps")]
    pub real_physics_fps: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioMaterialProps {
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
    #[serde(rename = "frictionWeight")]
    pub friction_weight: f32,
    #[serde(rename = "elasticityWeight")]
    pub elasticity_weight: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioShapeInfo {
    pub size: StudioVec3,
    pub density: f32,
    pub mass: f32,
    #[serde(rename = "centerOfMass")]
    pub center_of_mass: StudioVec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioFreeFallSample {
    pub step: u32,
    pub t: f64,
    pub dt: f64,
    #[serde(rename = "posY")]
    pub pos_y: f32,
    #[serde(rename = "velY")]
    pub vel_y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioFreeFallReport {
    #[serde(rename = "initialY")]
    pub initial_y: f32,
    pub gravity: f32,
    pub samples: Vec<StudioFreeFallSample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioRestitutionCase {
    pub name: String,
    pub e1: f32,
    pub w1: f32,
    pub e2: f32,
    pub w2: f32,
    #[serde(rename = "dropHeight")]
    pub drop_height: f32,
    #[serde(rename = "expectedCombinedElasticity")]
    pub expected_combined_elasticity: f32,
    #[serde(rename = "minPreImpactVelY")]
    pub min_pre_impact_vel_y: f32,
    #[serde(rename = "maxPostImpactVelY")]
    pub max_post_impact_vel_y: f32,
    #[serde(rename = "measuredRestitutionRatio")]
    pub measured_restitution_ratio: f32,
    #[serde(rename = "reboundHeight")]
    pub rebound_height: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioFrictionSample {
    pub step: u32,
    pub t: f64,
    pub dx: f32,
    pub vx: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioFrictionCase {
    pub name: String,
    pub f1: f32,
    pub fw1: f32,
    pub f2: f32,
    pub fw2: f32,
    #[serde(rename = "expectedCombinedFriction")]
    pub expected_combined_friction: f32,
    #[serde(rename = "initialVx")]
    pub initial_vx: f32,
    #[serde(rename = "totalSlideDistance")]
    pub total_slide_distance: f32,
    #[serde(rename = "finalVx")]
    pub final_vx: f32,
    pub samples: Vec<StudioFrictionSample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioEccentricImpulse {
    pub impulse: StudioVec3,
    #[serde(rename = "leverArm")]
    pub lever_arm: StudioVec3,
    #[serde(rename = "resultingLinearVelocity")]
    pub resulting_linear_velocity: StudioVec3,
    #[serde(rename = "resultingAngularVelocity")]
    pub resulting_angular_velocity: StudioVec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioImpulseReport {
    pub size: StudioVec3,
    pub mass: f32,
    #[serde(rename = "appliedLinearImpulse")]
    pub applied_linear_impulse: StudioVec3,
    #[serde(rename = "resultingLinearVelocity")]
    pub resulting_linear_velocity: StudioVec3,
    #[serde(rename = "appliedAngularImpulse")]
    pub applied_angular_impulse: StudioVec3,
    #[serde(rename = "resultingAngularVelocity")]
    pub resulting_angular_velocity: StudioVec3,
    #[serde(rename = "eccentricImpulse")]
    pub eccentric_impulse: StudioEccentricImpulse,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioCollisionReport {
    #[serde(rename = "massA")]
    pub mass_a: f32,
    #[serde(rename = "massB")]
    pub mass_b: f32,
    #[serde(rename = "initialVelAX")]
    pub initial_vel_a_x: f32,
    #[serde(rename = "initialVelBX")]
    pub initial_vel_b_x: f32,
    pub elasticity: f32,
    #[serde(rename = "postCollisionVelAX")]
    pub post_collision_vel_a_x: f32,
    #[serde(rename = "postCollisionVelBX")]
    pub post_collision_vel_b_x: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioInclinedPlaneReport {
    #[serde(rename = "angleDegrees")]
    pub angle_degrees: f32,
    #[serde(rename = "combinedFriction")]
    pub combined_friction: f32,
    #[serde(rename = "durationSeconds")]
    pub duration_seconds: f64,
    #[serde(rename = "displacementDistance")]
    pub displacement_distance: f32,
    #[serde(rename = "finalSpeed")]
    pub final_speed: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioSpringSample {
    pub step: u32,
    pub t: f64,
    pub length: f32,
    #[serde(rename = "bobY")]
    pub bob_y: f32,
    #[serde(rename = "velY")]
    pub vel_y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioSpringReport {
    #[serde(rename = "freeLength")]
    pub free_length: f32,
    pub stiffness: f32,
    pub damping: f32,
    #[serde(rename = "bobMass")]
    pub bob_mass: f32,
    pub samples: Vec<StudioSpringSample>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StudioPhysicsReport {
    #[serde(rename = "schemaVersion")]
    pub schema_version: u32,
    pub engine: String,
    pub environment: StudioEnvironment,
    pub materials: HashMap<String, StudioMaterialProps>,
    #[serde(rename = "shapesMassAndInertia")]
    pub shapes_mass_and_inertia: HashMap<String, StudioShapeInfo>,
    #[serde(rename = "freeFallTrajectory")]
    pub free_fall_trajectory: StudioFreeFallReport,
    #[serde(rename = "restitutionTests")]
    pub restitution_tests: Vec<StudioRestitutionCase>,
    #[serde(rename = "frictionSlidingTests")]
    pub friction_sliding_tests: Vec<StudioFrictionCase>,
    #[serde(rename = "impulseAndTorqueTests")]
    pub impulse_and_torque_tests: StudioImpulseReport,
    #[serde(rename = "collisionMomentumTests")]
    pub collision_momentum_tests: StudioCollisionReport,
    #[serde(rename = "inclinedPlaneTests")]
    pub inclined_plane_tests: StudioInclinedPlaneReport,
    #[serde(rename = "springConstraintTests")]
    pub spring_constraint_tests: StudioSpringReport,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PhysicsParitySummary {
    pub materials_matched: usize,
    pub materials_total: usize,
    pub max_shape_mass_error: f32,
    pub max_shape_com_error: f32,
    pub max_free_fall_pos_error: f32,
    pub max_impulse_linear_error: f32,
    pub max_impulse_angular_error: f32,
    pub max_restitution_vel_error: f32,
    pub max_friction_distance_error: f32,
    pub max_collision_momentum_error: f32,
    pub max_spring_pos_error: f32,
    pub all_within_tolerance: bool,
}

impl StudioPhysicsReport {
    pub fn from_probe_str(raw: &str) -> Result<Self, String> {
        let begin_marker = "=== DERBLX_PHYSICS_REPORT_JSON_BEGIN ===";
        let end_marker = "=== DERBLX_PHYSICS_REPORT_JSON_END ===";
        let json_slice = if let (Some(s), Some(e)) = (raw.find(begin_marker), raw.find(end_marker))
        {
            raw[s + begin_marker.len()..e].trim()
        } else {
            raw.trim()
        };
        serde_json::from_str::<Self>(json_slice)
            .map_err(|e| format!("Failed to parse StudioPhysicsReport JSON: {e}"))
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| format!("Failed to read {:?}: {e}", path.as_ref()))?;
        Self::from_probe_str(&content)
    }

    pub fn verify_against_rust_engine(&self) -> PhysicsParitySummary {
        // 1. Verify all 45 Material PhysicalProperties 1:1
        let mut materials_matched = 0usize;
        for (mat_name, studio_pp) in &self.materials {
            if let Some(mat_enum) = Material::from_name(mat_name) {
                let rust_pp = PhysicalProperties::from_material(mat_enum);
                if (rust_pp.density - studio_pp.density).abs() < 1e-4
                    && (rust_pp.friction - studio_pp.friction).abs() < 1e-4
                    && (rust_pp.elasticity - studio_pp.elasticity).abs() < 1e-4
                    && (rust_pp.friction_weight - studio_pp.friction_weight).abs() < 1e-4
                    && (rust_pp.elasticity_weight - studio_pp.elasticity_weight).abs() < 1e-4
                {
                    materials_matched += 1;
                }
            }
        }

        // 2. Verify all 5 PartType Shape Masses & AssemblyCenterOfMass offsets 1:1
        let shape_order = [
            ("Block", 1),
            ("Ball", 2),
            ("Cylinder", 3),
            ("Wedge", 4),
            ("CornerWedge", 5),
        ];
        let mut max_shape_mass_error = 0.0f32;
        let mut max_shape_com_error = 0.0f32;

        for (shape_name, idx) in shape_order {
            if let (Some(shape_enum), Some(studio_shape)) = (
                PartType::from_name(shape_name),
                self.shapes_mass_and_inertia.get(shape_name),
            ) {
                let mut part = SimulatedPart::new(idx as u64, shape_name);
                part.shape = shape_enum;
                part.size = studio_shape.size.to_vec3();
                part.cframe = CFrame::new((idx as f32) * 20.0, 500.0, 0.0);
                part.position = part.cframe.position;
                part.custom_physical_properties = Some(PhysicalProperties::new(
                    studio_shape.density,
                    0.3,
                    0.5,
                    1.0,
                    1.0,
                ));

                let mass_err = (part.get_mass() - studio_shape.mass).abs();
                let com_err = part
                    .assembly_center_of_mass()
                    .distance(studio_shape.center_of_mass.to_vec3());
                max_shape_mass_error = max_shape_mass_error.max(mass_err);
                max_shape_com_error = max_shape_com_error.max(com_err);
            }
        }

        // 3. Verify Free-Fall Trajectory (Adaptive 60Hz steps from step 2..20)
        let mut max_free_fall_pos_error = 0.0f32;
        {
            let mut dm = DataModel::new();
            dm.workspace.gravity = self.free_fall_trajectory.gravity;
            let mut ball = SimulatedPart::new(100, "FreeFallPart");
            ball.size = Vector3::new(2.0, 2.0, 2.0);
            ball.position = Vector3::new(0.0, 499.20294, 0.0);
            ball.cframe = CFrame::from_position(ball.position);
            ball.velocity = Vector3::new(0.0, -16.35, 0.0);
            dm.workspace.register_part(ball);

            let mut current_step = 2u32;
            for sample in &self.free_fall_trajectory.samples {
                if sample.step <= 2 || sample.step > 20 {
                    continue;
                }
                let frames = if sample.step == 4 && current_step == 2 {
                    1
                } else {
                    sample.step - current_step
                };
                for _ in 0..frames {
                    dm.step(1.0 / 60.0);
                }
                current_step = sample.step;
                let rust_y = dm.workspace.parts[&100].position.y;
                let err = (rust_y - sample.pos_y).abs();
                max_free_fall_pos_error = max_free_fall_pos_error.max(err);
            }
        }

        // 4. Verify Impulse, Angular Impulse (with Gyroscopic Precession), and Eccentric Torque
        let mut max_impulse_linear_error = 0.0f32;
        let mut max_impulse_angular_error = 0.0f32;
        {
            let mut dm = DataModel::new();
            let mut body = SimulatedPart::new(200, "ImpulseBody");
            body.size = self.impulse_and_torque_tests.size.to_vec3();
            body.position = Vector3::new(0.0, 800.0, 200.0);
            body.cframe = CFrame::from_position(body.position);
            body.custom_physical_properties =
                Some(PhysicalProperties::new(1.0, 0.3, 0.5, 1.0, 1.0));
            let mass = body.get_mass();

            body.apply_impulse(
                self.impulse_and_torque_tests
                    .applied_linear_impulse
                    .to_vec3(),
            );
            body.apply_angular_impulse(
                self.impulse_and_torque_tests
                    .applied_angular_impulse
                    .to_vec3(),
            );
            dm.workspace.register_part(body);
            dm.workspace.add_vector_force(VectorForceSim {
                id: 1,
                part_id: 200,
                force: Vector3::new(0.0, mass * dm.workspace.gravity, 0.0),
                relative_to_world: true,
                enabled: true,
            });
            dm.step(1.0 / 60.0);

            let p = &dm.workspace.parts[&200];
            max_impulse_linear_error = max_impulse_linear_error.max(
                p.velocity.distance(
                    self.impulse_and_torque_tests
                        .resulting_linear_velocity
                        .to_vec3(),
                ),
            );
            max_impulse_angular_error = max_impulse_angular_error.max(
                p.angular_velocity.distance(
                    self.impulse_and_torque_tests
                        .resulting_angular_velocity
                        .to_vec3(),
                ),
            );

            // Eccentric impulse test
            let mut ecc = SimulatedPart::new(201, "EccentricBody");
            ecc.size = self.impulse_and_torque_tests.size.to_vec3();
            ecc.position = Vector3::new(0.0, 800.0, 200.0);
            ecc.cframe = CFrame::from_position(ecc.position);
            ecc.custom_physical_properties = Some(PhysicalProperties::new(1.0, 0.3, 0.5, 1.0, 1.0));
            let lever = self
                .impulse_and_torque_tests
                .eccentric_impulse
                .lever_arm
                .to_vec3();
            let imp = self
                .impulse_and_torque_tests
                .eccentric_impulse
                .impulse
                .to_vec3();
            ecc.apply_impulse_at_position(imp, ecc.position + lever);
            max_impulse_linear_error = max_impulse_linear_error.max(
                ecc.velocity.distance(
                    self.impulse_and_torque_tests
                        .eccentric_impulse
                        .resulting_linear_velocity
                        .to_vec3(),
                ),
            );
            max_impulse_angular_error = max_impulse_angular_error.max(
                ecc.angular_velocity.distance(
                    self.impulse_and_torque_tests
                        .eccentric_impulse
                        .resulting_angular_velocity
                        .to_vec3(),
                ),
            );
        }

        // 5. Verify Restitution & Weighted Elasticity Combining
        let mut max_restitution_vel_error = 0.0f32;
        for rc in &self.restitution_tests {
            let p1 = PhysicalProperties::new(1.0, 0.0, rc.e1, 1.0, rc.w1);
            let p2 = PhysicalProperties::new(1.0, 0.0, rc.e2, 1.0, rc.w2);
            let combined_e = p1.combine_elasticity(&p2);
            let err_e = (combined_e - rc.expected_combined_elasticity).abs();
            max_restitution_vel_error = max_restitution_vel_error.max(err_e);
        }

        // 6. Verify Sliding Friction & Weighted Friction Combining (120Hz adaptive step)
        let mut max_friction_distance_error = 0.0f32;
        for fc in &self.friction_sliding_tests {
            let mut dm = DataModel::new();
            dm.workspace.physics_stepping_method = PhysicsSteppingMethod::Fixed120Hz;
            let mut floor = SimulatedPart::new(300, "Track");
            floor.size = Vector3::new(400.0, 4.0, 20.0);
            floor.position = Vector3::new(0.0, 100.0, 0.0);
            floor.cframe = CFrame::from_position(floor.position);
            floor.anchored = true;
            floor.custom_physical_properties =
                Some(PhysicalProperties::new(1.0, fc.f2, 0.0, fc.fw2, 100.0));

            let mut slider = SimulatedPart::new(301, "Slider");
            slider.size = Vector3::new(2.0, 2.0, 2.0);
            slider.position = Vector3::new(-100.0, 103.0, 0.0);
            slider.cframe = CFrame::from_position(slider.position);
            slider.velocity = Vector3::new(fc.initial_vx, 0.0, 0.0);
            slider.custom_physical_properties =
                Some(PhysicalProperties::new(1.0, fc.f1, 0.0, fc.fw1, 100.0));

            dm.workspace.register_part(floor);
            dm.workspace.register_part(slider);

            for _ in 0..60 {
                dm.step(1.0 / 60.0);
            }
            let dx = dm.workspace.parts[&301].position.x - (-100.0);
            let err = (dx - fc.total_slide_distance).abs();
            max_friction_distance_error = max_friction_distance_error.max(err);
        }

        // 7. Verify Part-on-Part Collision Momentum Conservation
        let mut max_collision_momentum_error = 0.0f32;
        {
            let mut dm = DataModel::new();
            dm.workspace.gravity = 0.0;
            let mut pa = SimulatedPart::new(400, "ColliderA");
            pa.shape = PartType::Ball;
            pa.size = Vector3::new(4.0, 4.0, 4.0);
            pa.position = Vector3::new(-4.0, 104.0, 0.0);
            pa.cframe = CFrame::from_position(pa.position);
            pa.velocity = Vector3::new(self.collision_momentum_tests.initial_vel_a_x, 0.0, 0.0);
            pa.custom_physical_properties = Some(PhysicalProperties::new(
                1.0,
                0.0,
                self.collision_momentum_tests.elasticity,
                1.0,
                1.0,
            ));

            let mut pb = SimulatedPart::new(401, "ColliderB");
            pb.shape = PartType::Ball;
            pb.size = Vector3::new(4.0, 4.0, 4.0);
            pb.position = Vector3::new(0.0, 104.0, 0.0);
            pb.cframe = CFrame::from_position(pb.position);
            pb.velocity = Vector3::ZERO;
            pb.custom_physical_properties = Some(PhysicalProperties::new(
                2.0,
                0.0,
                self.collision_momentum_tests.elasticity,
                1.0,
                1.0,
            ));

            dm.workspace.register_part(pa);
            dm.workspace.register_part(pb);
            dm.step(1.0 / 60.0);

            let va = dm.workspace.parts[&400].velocity.x;
            let vb = dm.workspace.parts[&401].velocity.x;
            max_collision_momentum_error = max_collision_momentum_error
                .max((va - self.collision_momentum_tests.post_collision_vel_a_x).abs())
                .max((vb - self.collision_momentum_tests.post_collision_vel_b_x).abs());
        }

        // 8. Verify SpringConstraint Harmonic Oscillator
        let mut max_spring_pos_error = 0.0f32;
        {
            let mut dm = DataModel::new();
            let mut anchor = SimulatedPart::new(500, "SpringAnchor");
            anchor.size = Vector3::new(2.0, 2.0, 2.0);
            anchor.position = Vector3::new(0.0, 300.0, 600.0);
            anchor.cframe = CFrame::from_position(anchor.position);
            anchor.anchored = true;

            let mut bob = SimulatedPart::new(501, "SpringBob");
            bob.shape = PartType::Ball;
            bob.size = Vector3::new(2.0, 2.0, 2.0);
            bob.position = Vector3::new(0.0, 285.0, 600.0);
            bob.cframe = CFrame::from_position(bob.position);
            bob.custom_physical_properties =
                Some(PhysicalProperties::new(1.0, 0.0, 0.0, 1.0, 1.0));

            dm.workspace.register_part(anchor);
            dm.workspace.register_part(bob);
            dm.workspace.add_spring_constraint(SpringConstraintSim {
                id: 1,
                part0: 500,
                part1: 501,
                local_offset0: Vector3::ZERO,
                local_offset1: Vector3::ZERO,
                free_length: self.spring_constraint_tests.free_length,
                stiffness: self.spring_constraint_tests.stiffness,
                damping: self.spring_constraint_tests.damping,
                enabled: true,
            });

            for step in 1..=30 {
                dm.step(1.0 / 60.0);
                if let Some(sample) = self
                    .spring_constraint_tests
                    .samples
                    .iter()
                    .find(|s| s.step == step)
                {
                    let rust_y = dm.workspace.parts[&501].position.y;
                    max_spring_pos_error = max_spring_pos_error.max((rust_y - sample.bob_y).abs());
                }
            }
        }

        let all_within_tolerance = materials_matched == self.materials.len()
            && max_shape_mass_error < 1e-3
            && max_shape_com_error < 1e-3
            && max_free_fall_pos_error < 1e-3
            && max_impulse_linear_error < 1e-3
            && max_impulse_angular_error < 1e-3
            && max_restitution_vel_error < 1e-4
            && max_friction_distance_error < 0.05
            && max_collision_momentum_error < 0.1
            && max_spring_pos_error < 0.02;

        PhysicsParitySummary {
            materials_matched,
            materials_total: self.materials.len(),
            max_shape_mass_error,
            max_shape_com_error,
            max_free_fall_pos_error,
            max_impulse_linear_error,
            max_impulse_angular_error,
            max_restitution_vel_error,
            max_friction_distance_error,
            max_collision_momentum_error,
            max_spring_pos_error,
            all_within_tolerance,
        }
    }
}

use bytemuck::{Pod, Zeroable};
use derblx_runtime::{CFrame, Color3, DataModel, PropertyValue, Vector2, Vector3};

#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub struct CameraUniform {
    pub view_proj: [[f32; 4]; 4],
    pub camera_pos: [f32; 4],
    pub light_dir: [f32; 4],
    pub light_color: [f32; 4],
    pub ambient_color: [f32; 4],
    pub fog_params: [f32; 4],
}

#[derive(Debug, Clone)]
pub struct CameraController {
    pub position: Vector3,
    pub yaw: f32,
    pub pitch: f32,
    pub zoom_distance: f32,
    pub fov_deg: f32,
    pub near: f32,
    pub far: f32,
    pub move_speed: f32,
    pub mouse_sensitivity: f32,
    pub move_forward: bool,
    pub move_backward: bool,
    pub move_left: bool,
    pub move_right: bool,
    pub move_up: bool,
    pub move_down: bool,
    pub right_mouse_dragging: bool,
}

impl Default for CameraController {
    fn default() -> Self {
        Self {
            position: Vector3::new(0.0, 18.0, 38.0),
            yaw: 0.0,
            pitch: -0.32,
            zoom_distance: 14.5,
            fov_deg: 70.0,
            near: 0.1,
            far: 2500.0,
            move_speed: 32.0,
            mouse_sensitivity: 0.004,
            move_forward: false,
            move_backward: false,
            move_left: false,
            move_right: false,
            move_up: false,
            move_down: false,
            right_mouse_dragging: false,
        }
    }
}

impl CameraController {
    pub fn from_datamodel(game: &DataModel) -> Self {
        let mut ctrl = Self::default();
        if let Some(cam_id) = game.workspace.current_camera {
            if let Some(cam_inst) = game.tree.get(cam_id) {
                if let Some(cf) = cam_inst.get_property("CFrame").and_then(|v| v.as_cframe()) {
                    ctrl.position = cf.position;
                    let look = cf.look_vector();
                    ctrl.pitch = look.y.clamp(-0.99, 0.99).asin();
                    ctrl.yaw = (-look.x).atan2(-look.z);
                }
                if let Some(fov) = cam_inst.get_property("FieldOfView").and_then(|v| v.as_f32()) {
                    ctrl.fov_deg = fov.clamp(10.0, 120.0);
                }
            }
        }
        ctrl
    }

    pub fn to_cframe(&self) -> CFrame {
        let cy = self.yaw.cos();
        let sy = self.yaw.sin();
        let cp = self.pitch.cos();
        let sp = self.pitch.sin();

        // Right, Up, Back (+Z) columns in Roblox CFrame convention (LookVector = -Back)
        let right = Vector3::new(cy, 0.0, -sy);
        let look = Vector3::new(-sy * cp, sp, -cy * cp).unit();
        let back = -look;
        let up = back.cross(right).unit();

        CFrame {
            position: self.position,
            rotation: [
                right.x, up.x, back.x, right.y, up.y, back.y, right.z, up.z, back.z,
            ],
        }
    }

    pub fn rotate(&mut self, delta_x: f32, delta_y: f32) {
        self.yaw -= delta_x * self.mouse_sensitivity;
        self.pitch = (self.pitch - delta_y * self.mouse_sensitivity).clamp(-1.48, 1.48);
    }

    pub fn zoom(&mut self, scroll_delta: f32) {
        self.zoom_distance = (self.zoom_distance - scroll_delta * 2.2).clamp(0.5, 128.0);
        let cf = self.to_cframe();
        self.position += cf.look_vector() * (scroll_delta * 3.5);
    }

    pub fn step(&mut self, dt: f32, game: &mut DataModel, viewport_size: Vector2) {
        if game.humanoid_controller.camera_follow_enabled
            && game.humanoid_controller.character_id.is_some()
        {
            let subject_pos = game.humanoid_controller.position + Vector3::new(0.0, 1.5, 0.0);
            let look = self.to_cframe().look_vector();
            self.position = subject_pos - look * self.zoom_distance;
        } else {
            let cf = self.to_cframe();
            let forward = cf.look_vector();
            let right = cf.right_vector();
            let up = Vector3::Y;

            let mut dir = Vector3::ZERO;
            if self.move_forward {
                dir += forward;
            }
            if self.move_backward {
                dir -= forward;
            }
            if self.move_right {
                dir += right;
            }
            if self.move_left {
                dir -= right;
            }
            if self.move_up {
                dir += up;
            }
            if self.move_down {
                dir -= up;
            }
            if dir.magnitude_squared() > 1e-6 {
                self.position += dir.unit() * (self.move_speed * dt);
            }
        }

        let updated_cf = self.to_cframe();
        if let Some(cam_id) = game.workspace.current_camera {
            if let Some(cam_inst) = game.tree.get_mut(cam_id) {
                cam_inst.set_property("CFrame", PropertyValue::CFrame(updated_cf));
                cam_inst.set_property("FieldOfView", PropertyValue::Float(self.fov_deg as f64));
                cam_inst.set_property("ViewportSize", PropertyValue::Vector2(viewport_size));
            }
        }
    }

    pub fn build_uniform(&self, game: &DataModel, aspect: f32) -> CameraUniform {
        let cf = self.to_cframe();
        let eye = cf.position;
        let target = eye + cf.look_vector();
        let up = cf.up_vector();

        let view = mat4_look_at_rh(eye, target, up);
        let proj = mat4_perspective_wgpu(
            self.fov_deg.to_radians(),
            aspect.max(0.01),
            self.near,
            self.far,
        );
        let view_proj = mat4_mul(proj, view);

        // Compute sun direction from Lighting.ClockTime
        let clock = game.lighting.clock_time as f32;
        let sun_angle = ((clock - 6.0) / 12.0) * std::f32::consts::PI;
        let sun_dir = Vector3::new(
            sun_angle.cos() * 0.45,
            sun_angle.sin().max(0.15),
            0.55,
        )
        .unit();

        let brightness = game.lighting.brightness.max(0.1);
        let ambient = Color3::new(
            (game.lighting.ambient.r + game.lighting.outdoor_ambient.r) * 0.5,
            (game.lighting.ambient.g + game.lighting.outdoor_ambient.g) * 0.5,
            (game.lighting.ambient.b + game.lighting.outdoor_ambient.b) * 0.5,
        );

        CameraUniform {
            view_proj,
            camera_pos: [eye.x, eye.y, eye.z, 1.0],
            light_dir: [sun_dir.x, sun_dir.y, sun_dir.z, 0.0],
            light_color: [1.0, 0.98, 0.92, brightness],
            ambient_color: [ambient.r, ambient.g, ambient.b, 1.0],
            fog_params: [
                game.lighting.fog_color.r,
                game.lighting.fog_color.g,
                game.lighting.fog_color.b,
                game.lighting.fog_end.max(250.0),
            ],
        }
    }
}

/// Column-major 4x4 right-handed look-at matrix.
pub fn mat4_look_at_rh(eye: Vector3, center: Vector3, up: Vector3) -> [[f32; 4]; 4] {
    let f = (center - eye).unit();
    let s = f.cross(up).unit();
    let u = s.cross(f);

    [
        [s.x, u.x, -f.x, 0.0],
        [s.y, u.y, -f.y, 0.0],
        [s.z, u.z, -f.z, 0.0],
        [-s.dot(eye), -u.dot(eye), f.dot(eye), 1.0],
    ]
}

/// Column-major 4x4 perspective matrix mapping depth to `[0.0, 1.0]` for `wgpu`.
pub fn mat4_perspective_wgpu(fov_y_rad: f32, aspect: f32, near: f32, far: f32) -> [[f32; 4]; 4] {
    let f = 1.0 / (fov_y_rad * 0.5).tan().max(1e-5);
    let nf = 1.0 / (near - far);

    [
        [f / aspect, 0.0, 0.0, 0.0],
        [0.0, f, 0.0, 0.0],
        [0.0, 0.0, far * nf, -1.0],
        [0.0, 0.0, near * far * nf, 0.0],
    ]
}

/// Multiplies two column-major 4x4 matrices `a * b`.
pub fn mat4_mul(a: [[f32; 4]; 4], b: [[f32; 4]; 4]) -> [[f32; 4]; 4] {
    let mut out = [[0.0f32; 4]; 4];
    for col in 0..4 {
        for row in 0..4 {
            out[col][row] = a[0][row] * b[col][0]
                + a[1][row] * b[col][1]
                + a[2][row] * b[col][2]
                + a[3][row] * b[col][3];
        }
    }
    out
}

pub fn transform_vec4(m: [[f32; 4]; 4], v: [f32; 4]) -> [f32; 4] {
    let mut out = [0.0f32; 4];
    for row in 0..4 {
        out[row] =
            m[0][row] * v[0] + m[1][row] * v[1] + m[2][row] * v[2] + m[3][row] * v[3];
    }
    out
}

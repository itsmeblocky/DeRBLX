use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::{Add, AddAssign, Div, Mul, Neg, Sub, SubAssign};

pub type InstanceId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn magnitude(self) -> f32 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn unit(self) -> Self {
        let m = self.magnitude();
        if m > 1e-6 {
            Self::new(self.x / m, self.y / m)
        } else {
            Self::ZERO
        }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self::new(
            self.x + (goal.x - self.x) * alpha,
            self.y + (goal.y - self.y) * alpha,
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const ONE: Self = Self { x: 1.0, y: 1.0, z: 1.0 };
    pub const X_AXIS: Self = Self { x: 1.0, y: 0.0, z: 0.0 };
    pub const Y_AXIS: Self = Self { x: 0.0, y: 1.0, z: 0.0 };
    pub const Z_AXIS: Self = Self { x: 0.0, y: 0.0, z: 1.0 };
    pub const X: Self = Self::X_AXIS;
    pub const Y: Self = Self::Y_AXIS;
    pub const Z: Self = Self::Z_AXIS;

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn magnitude_squared(self) -> f32 {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn magnitude(self) -> f32 {
        self.magnitude_squared().sqrt()
    }

    pub fn unit(self) -> Self {
        let m = self.magnitude();
        if m > 1e-6 {
            Self::new(self.x / m, self.y / m, self.z / m)
        } else {
            Self::ZERO
        }
    }

    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self::new(
            self.x + (goal.x - self.x) * alpha,
            self.y + (goal.y - self.y) * alpha,
            self.z + (goal.z - self.z) * alpha,
        )
    }

    pub fn distance(self, other: Self) -> f32 {
        (self - other).magnitude()
    }
}

impl Add for Vector3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for Vector3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Sub for Vector3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for Vector3 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Mul<f32> for Vector3 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self::Output {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl Div<f32> for Vector3 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self::Output {
        Self::new(self.x / rhs, self.y / rhs, self.z / rhs)
    }
}

impl Neg for Vector3 {
    type Output = Self;
    fn neg(self) -> Self::Output {
        Self::new(-self.x, -self.y, -self.z)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CFrame {
    pub position: Vector3,
    pub rotation: [f32; 9],
}

impl Default for CFrame {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl CFrame {
    pub const IDENTITY: Self = Self {
        position: Vector3::ZERO,
        rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
    };

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self {
            position: Vector3::new(x, y, z),
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub const fn from_position(position: Vector3) -> Self {
        Self {
            position,
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
        }
    }

    pub fn look_at(at: Vector3, look_at: Vector3, up: Vector3) -> Self {
        let back = (at - look_at).unit();
        let right = up.cross(back).unit();
        let true_up = back.cross(right).unit();
        Self {
            position: at,
            rotation: [
                right.x, true_up.x, back.x, right.y, true_up.y, back.y, right.z, true_up.z, back.z,
            ],
        }
    }

    pub fn right_vector(&self) -> Vector3 {
        Vector3::new(self.rotation[0], self.rotation[3], self.rotation[6])
    }

    pub fn up_vector(&self) -> Vector3 {
        Vector3::new(self.rotation[1], self.rotation[4], self.rotation[7])
    }

    pub fn look_vector(&self) -> Vector3 {
        Vector3::new(-self.rotation[2], -self.rotation[5], -self.rotation[8])
    }

    pub fn from_euler_angles_xyz(rx: f32, ry: f32, rz: f32) -> Self {
        let (sx, cx) = rx.sin_cos();
        let (sy, cy) = ry.sin_cos();
        let (sz, cz) = rz.sin_cos();

        Self {
            position: Vector3::ZERO,
            rotation: [
                cy * cz,
                -cy * sz,
                sy,
                sx * sy * cz + cx * sz,
                -sx * sy * sz + cx * cz,
                -sx * cy,
                -cx * sy * cz + sx * sz,
                cx * sy * sz + sx * cz,
                cx * cy,
            ],
        }
    }

    pub fn vector_to_world_space(&self, v: Vector3) -> Vector3 {
        Vector3::new(
            self.rotation[0] * v.x + self.rotation[1] * v.y + self.rotation[2] * v.z,
            self.rotation[3] * v.x + self.rotation[4] * v.y + self.rotation[5] * v.z,
            self.rotation[6] * v.x + self.rotation[7] * v.y + self.rotation[8] * v.z,
        )
    }

    pub fn vector_to_object_space(&self, v: Vector3) -> Vector3 {
        Vector3::new(
            self.rotation[0] * v.x + self.rotation[3] * v.y + self.rotation[6] * v.z,
            self.rotation[1] * v.x + self.rotation[4] * v.y + self.rotation[7] * v.z,
            self.rotation[2] * v.x + self.rotation[5] * v.y + self.rotation[8] * v.z,
        )
    }

    pub fn point_to_world_space(&self, p: Vector3) -> Vector3 {
        self.position + self.vector_to_world_space(p)
    }

    pub fn point_to_object_space(&self, p: Vector3) -> Vector3 {
        self.vector_to_object_space(p - self.position)
    }

    pub fn from_axis_angle(axis: Vector3, angle_rad: f32) -> Self {
        let u = axis.unit();
        if u.magnitude() < 1e-6 || angle_rad.abs() < 1e-8 {
            return Self::IDENTITY;
        }
        let (s, c) = angle_rad.sin_cos();
        let t = 1.0 - c;
        Self {
            position: Vector3::ZERO,
            rotation: [
                t * u.x * u.x + c,
                t * u.x * u.y - s * u.z,
                t * u.x * u.z + s * u.y,
                t * u.x * u.y + s * u.z,
                t * u.y * u.y + c,
                t * u.y * u.z - s * u.x,
                t * u.x * u.z - s * u.y,
                t * u.y * u.z + s * u.x,
                t * u.z * u.z + c,
            ],
        }
    }

    pub fn lerp(&self, goal: &Self, alpha: f32) -> Self {
        let mut rot = [0.0f32; 9];
        for i in 0..9 {
            rot[i] = self.rotation[i] + (goal.rotation[i] - self.rotation[i]) * alpha;
        }
        Self {
            position: self.position.lerp(goal.position, alpha),
            rotation: rot,
        }
    }
}

impl Mul for CFrame {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self::Output {
        let a = &self.rotation;
        let b = &rhs.rotation;
        let rot = [
            a[0] * b[0] + a[1] * b[3] + a[2] * b[6],
            a[0] * b[1] + a[1] * b[4] + a[2] * b[7],
            a[0] * b[2] + a[1] * b[5] + a[2] * b[8],
            a[3] * b[0] + a[4] * b[3] + a[5] * b[6],
            a[3] * b[1] + a[4] * b[4] + a[5] * b[7],
            a[3] * b[2] + a[4] * b[5] + a[5] * b[8],
            a[6] * b[0] + a[7] * b[3] + a[8] * b[6],
            a[6] * b[1] + a[7] * b[4] + a[8] * b[7],
            a[6] * b[2] + a[7] * b[5] + a[8] * b[8],
        ];
        Self {
            position: self.point_to_world_space(rhs.position),
            rotation: rot,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

impl Color3 {
    pub const WHITE: Self = Self { r: 1.0, g: 1.0, b: 1.0 };
    pub const BLACK: Self = Self { r: 0.0, g: 0.0, b: 0.0 };

    pub const fn new(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    pub fn from_rgb(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
        }
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self::new(
            self.r + (goal.r - self.r) * alpha,
            self.g + (goal.g - self.g) * alpha,
            self.b + (goal.b - self.b) * alpha,
        )
    }

    pub fn to_hex(self) -> String {
        let r = (self.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g = (self.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b = (self.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        format!("{:02X}{:02X}{:02X}", r, g, b)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrickColor {
    pub number: u32,
    pub name: String,
    pub color: Color3,
}

impl Default for BrickColor {
    fn default() -> Self {
        Self::from_name("Medium stone grey")
    }
}

impl BrickColor {
    pub fn from_name(name: &str) -> Self {
        match name {
            "Bright red" => Self {
                number: 21,
                name: "Bright red".to_string(),
                color: Color3::from_rgb(196, 40, 28),
            },
            "Bright blue" => Self {
                number: 23,
                name: "Bright blue".to_string(),
                color: Color3::from_rgb(13, 105, 172),
            },
            "Bright yellow" => Self {
                number: 24,
                name: "Bright yellow".to_string(),
                color: Color3::from_rgb(245, 205, 48),
            },
            "Bright green" => Self {
                number: 28,
                name: "Bright green".to_string(),
                color: Color3::from_rgb(75, 151, 75),
            },
            "White" => Self {
                number: 1,
                name: "White".to_string(),
                color: Color3::from_rgb(242, 243, 243),
            },
            "Really black" => Self {
                number: 1003,
                name: "Really black".to_string(),
                color: Color3::from_rgb(17, 17, 17),
            },
            _ => Self {
                number: 194,
                name: name.to_string(),
                color: Color3::from_rgb(163, 162, 165),
            },
        }
    }

    pub fn from_number(number: u16) -> Self {
        match number {
            1 => Self::from_name("White"),
            21 => Self::from_name("Bright red"),
            23 => Self::from_name("Bright blue"),
            24 => Self::from_name("Bright yellow"),
            28 => Self::from_name("Bright green"),
            1003 => Self::from_name("Really black"),
            _ => Self {
                number: number as u32,
                name: "Medium stone grey".to_string(),
                color: Color3::from_rgb(163, 162, 165),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct UDim {
    pub scale: f32,
    pub offset: i32,
}

impl UDim {
    pub const fn new(scale: f32, offset: i32) -> Self {
        Self { scale, offset }
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self {
            scale: self.scale + (goal.scale - self.scale) * alpha,
            offset: (self.offset as f32 + (goal.offset - self.offset) as f32 * alpha).round() as i32,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct UDim2 {
    pub x: UDim,
    pub y: UDim,
}

impl UDim2 {
    pub const fn new(x_scale: f32, x_offset: i32, y_scale: f32, y_offset: i32) -> Self {
        Self {
            x: UDim::new(x_scale, x_offset),
            y: UDim::new(y_scale, y_offset),
        }
    }

    pub const fn from_scale(x_scale: f32, y_scale: f32) -> Self {
        Self::new(x_scale, 0, y_scale, 0)
    }

    pub const fn from_offset(x_offset: i32, y_offset: i32) -> Self {
        Self::new(0.0, x_offset, 0.0, y_offset)
    }

    pub fn lerp(self, goal: Self, alpha: f32) -> Self {
        Self {
            x: self.x.lerp(goal.x, alpha),
            y: self.y.lerp(goal.y, alpha),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
pub struct NumberRange {
    pub min: f32,
    pub max: f32,
}

impl NumberRange {
    pub const fn new(min: f32, max: f32) -> Self {
        Self { min, max }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ray {
    pub origin: Vector3,
    pub direction: Vector3,
}

impl Ray {
    pub const fn new(origin: Vector3, direction: Vector3) -> Self {
        Self { origin, direction }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RaycastFilterType {
    Exclude,
    Include,
}

impl Default for RaycastFilterType {
    fn default() -> Self {
        Self::Exclude
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaycastParams {
    pub filter_descendants_instances: Vec<InstanceId>,
    pub filter_type: RaycastFilterType,
    pub ignore_water: bool,
    pub collision_group: String,
    pub respect_can_collide: bool,
}

impl Default for RaycastParams {
    fn default() -> Self {
        Self {
            filter_descendants_instances: Vec::new(),
            filter_type: RaycastFilterType::Exclude,
            ignore_water: false,
            collision_group: "Default".to_string(),
            respect_can_collide: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RaycastResult {
    pub instance_id: InstanceId,
    pub position: Vector3,
    pub normal: Vector3,
    pub distance: f32,
    pub material: Material,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Material {
    Air,
    Asphalt,
    Basalt,
    Brick,
    Cardboard,
    Carpet,
    CeramicTiles,
    ClayRoofTiles,
    Cobblestone,
    Concrete,
    CorrodedMetal,
    CrackedLava,
    DiamondPlate,
    Fabric,
    Foil,
    ForceField,
    Glacier,
    Glass,
    Granite,
    Grass,
    Ground,
    Ice,
    LeafyGrass,
    Leather,
    Limestone,
    Marble,
    Metal,
    Mud,
    Neon,
    Pavement,
    Pebble,
    Plaster,
    Plastic,
    Rock,
    RoofShingles,
    Rubber,
    Salt,
    Sand,
    Sandstone,
    Slate,
    SmoothPlastic,
    Snow,
    Water,
    Wood,
    WoodPlanks,
}

impl Default for Material {
    fn default() -> Self {
        Self::Plastic
    }
}

impl Material {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "Air" => Self::Air,
            "Asphalt" => Self::Asphalt,
            "Basalt" => Self::Basalt,
            "Brick" => Self::Brick,
            "Cardboard" => Self::Cardboard,
            "Carpet" => Self::Carpet,
            "CeramicTiles" => Self::CeramicTiles,
            "ClayRoofTiles" => Self::ClayRoofTiles,
            "Cobblestone" => Self::Cobblestone,
            "Concrete" => Self::Concrete,
            "CorrodedMetal" => Self::CorrodedMetal,
            "CrackedLava" => Self::CrackedLava,
            "DiamondPlate" => Self::DiamondPlate,
            "Fabric" => Self::Fabric,
            "Foil" => Self::Foil,
            "ForceField" => Self::ForceField,
            "Glacier" => Self::Glacier,
            "Glass" => Self::Glass,
            "Granite" => Self::Granite,
            "Grass" => Self::Grass,
            "Ground" => Self::Ground,
            "Ice" => Self::Ice,
            "LeafyGrass" => Self::LeafyGrass,
            "Leather" => Self::Leather,
            "Limestone" => Self::Limestone,
            "Marble" => Self::Marble,
            "Metal" => Self::Metal,
            "Mud" => Self::Mud,
            "Neon" => Self::Neon,
            "Pavement" => Self::Pavement,
            "Pebble" => Self::Pebble,
            "Plaster" => Self::Plaster,
            "Plastic" => Self::Plastic,
            "Rock" => Self::Rock,
            "RoofShingles" => Self::RoofShingles,
            "Rubber" => Self::Rubber,
            "Salt" => Self::Salt,
            "Sand" => Self::Sand,
            "Sandstone" => Self::Sandstone,
            "Slate" => Self::Slate,
            "SmoothPlastic" => Self::SmoothPlastic,
            "Snow" => Self::Snow,
            "Water" => Self::Water,
            "Wood" => Self::Wood,
            "WoodPlanks" => Self::WoodPlanks,
            _ => return None,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhysicalProperties {
    pub density: f32,
    pub friction: f32,
    pub elasticity: f32,
    pub friction_weight: f32,
    pub elasticity_weight: f32,
}

impl Default for PhysicalProperties {
    fn default() -> Self {
        Self::from_material(Material::Plastic)
    }
}

impl PhysicalProperties {
    pub const fn new(
        density: f32,
        friction: f32,
        elasticity: f32,
        friction_weight: f32,
        elasticity_weight: f32,
    ) -> Self {
        Self {
            density: if density < 0.01 { 0.01 } else { density },
            friction: if friction < 0.0 {
                0.0
            } else if friction > 2.0 {
                2.0
            } else {
                friction
            },
            elasticity: if elasticity < 0.0 {
                0.0
            } else if elasticity > 1.0 {
                1.0
            } else {
                elasticity
            },
            friction_weight: if friction_weight < 0.01 {
                0.01
            } else {
                friction_weight
            },
            elasticity_weight: if elasticity_weight < 0.01 {
                0.01
            } else {
                elasticity_weight
            },
        }
    }

    /// Exact 1:1 PhysicalProperties lookup table calibrated directly from Roblox Studio PGS.
    pub const fn from_material(material: Material) -> Self {
        match material {
            Material::Air => Self::new(0.01, 0.01, 0.01, 1.0, 1.0),
            Material::Asphalt => Self::new(2.36, 0.8, 0.2, 0.3, 1.0),
            Material::Basalt => Self::new(2.691, 0.7, 0.15, 0.3, 1.0),
            Material::Brick => Self::new(1.922, 0.8, 0.15, 0.3, 1.0),
            Material::Cardboard => Self::new(0.7, 0.5, 0.05, 1.0, 2.0),
            Material::Carpet => Self::new(1.1, 0.4, 0.25, 1.0, 2.0),
            Material::CeramicTiles => Self::new(2.4, 0.51, 0.2, 1.0, 1.0),
            Material::ClayRoofTiles => Self::new(2.0, 0.51, 0.2, 1.0, 1.0),
            Material::Cobblestone => Self::new(2.691, 0.5, 0.17, 1.0, 1.0),
            Material::Concrete => Self::new(2.403, 0.7, 0.2, 0.3, 1.0),
            Material::CorrodedMetal => Self::new(7.85, 0.7, 0.2, 1.0, 1.0),
            Material::CrackedLava => Self::new(2.691, 0.65, 0.15, 1.0, 1.0),
            Material::DiamondPlate => Self::new(7.85, 0.35, 0.25, 1.0, 1.0),
            Material::Fabric => Self::new(0.7, 0.35, 0.05, 1.0, 1.0),
            Material::Foil => Self::new(2.7, 0.4, 0.25, 1.0, 1.0),
            Material::ForceField => Self::new(2.403, 0.25, 0.2, 1.0, 1.0),
            Material::Glacier => Self::new(0.919, 0.05, 0.15, 2.0, 1.0),
            Material::Glass => Self::new(2.403, 0.25, 0.2, 1.0, 1.0),
            Material::Granite => Self::new(2.691, 0.4, 0.2, 1.0, 1.0),
            Material::Grass => Self::new(0.9, 0.4, 0.1, 1.0, 1.5),
            Material::Ground => Self::new(0.9, 0.45, 0.1, 1.0, 1.0),
            Material::Ice => Self::new(0.919, 0.02, 0.15, 3.0, 1.0),
            Material::LeafyGrass => Self::new(0.9, 0.4, 0.1, 2.0, 2.0),
            Material::Leather => Self::new(0.86, 0.35, 0.25, 1.0, 1.0),
            Material::Limestone => Self::new(2.691, 0.5, 0.15, 1.0, 1.0),
            Material::Marble => Self::new(2.563, 0.2, 0.17, 1.0, 1.0),
            Material::Metal => Self::new(7.85, 0.4, 0.25, 1.0, 1.0),
            Material::Mud => Self::new(0.9, 0.3, 0.07, 3.0, 4.0),
            Material::Neon => Self::new(0.7, 0.3, 0.2, 1.0, 1.0),
            Material::Pavement => Self::new(2.691, 0.5, 0.17, 0.3, 1.0),
            Material::Pebble => Self::new(2.403, 0.4, 0.17, 1.0, 1.5),
            Material::Plaster => Self::new(0.75, 0.6, 0.2, 0.3, 1.0),
            Material::Plastic => Self::new(0.7, 0.3, 0.5, 1.0, 1.0),
            Material::Rock => Self::new(2.691, 0.5, 0.17, 1.0, 1.0),
            Material::RoofShingles => Self::new(2.36, 0.8, 0.2, 0.3, 1.0),
            Material::Rubber => Self::new(1.3, 1.5, 0.95, 3.0, 2.0),
            Material::Salt => Self::new(2.165, 0.5, 0.05, 1.0, 1.0),
            Material::Sand => Self::new(1.602, 0.5, 0.05, 5.0, 2.5),
            Material::Sandstone => Self::new(2.691, 0.5, 0.15, 5.0, 1.0),
            Material::Slate => Self::new(2.691, 0.4, 0.2, 1.0, 1.0),
            Material::SmoothPlastic => Self::new(0.7, 0.2, 0.5, 1.0, 1.0),
            Material::Snow => Self::new(0.9, 0.3, 0.03, 3.0, 4.0),
            Material::Water => Self::new(1.0, 0.005, 0.01, 1.0, 1.0),
            Material::Wood => Self::new(0.35, 0.48, 0.2, 1.0, 1.0),
            Material::WoodPlanks => Self::new(0.35, 0.48, 0.2, 1.0, 1.0),
        }
    }

    /// Roblox's exact weighted average formula for combined contact friction:
    /// `(f1 * fw1 + f2 * fw2) / (fw1 + fw2)`
    pub fn combine_friction(&self, other: &Self) -> f32 {
        let denom = (self.friction_weight + other.friction_weight).max(1e-6);
        (self.friction * self.friction_weight + other.friction * other.friction_weight) / denom
    }

    /// Roblox's exact weighted average formula for combined contact elasticity:
    /// `(e1 * ew1 + e2 * ew2) / (ew1 + ew2)`
    pub fn combine_elasticity(&self, other: &Self) -> f32 {
        let denom = (self.elasticity_weight + other.elasticity_weight).max(1e-6);
        (self.elasticity * self.elasticity_weight + other.elasticity * other.elasticity_weight)
            / denom
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PartType {
    Ball,
    Block,
    Cylinder,
    Wedge,
    CornerWedge,
}

impl PartType {
    pub fn from_name(name: &str) -> Option<Self> {
        Some(match name {
            "Ball" => Self::Ball,
            "Block" => Self::Block,
            "Cylinder" => Self::Cylinder,
            "Wedge" => Self::Wedge,
            "CornerWedge" => Self::CornerWedge,
            _ => return None,
        })
    }

    /// Computes exact part volume in cubic studs matching Roblox Studio's native PGS geometry:
    /// - Block: `x * y * z`
    /// - Ball: sphere of radius `r = min(x, y, z) / 2` -> `(4/3) * pi * r^3`
    /// - Cylinder: height `x`, radius `r = min(y, z) / 2` -> `pi * r^2 * x`
    /// - Wedge: `0.5 * x * y * z`
    /// - CornerWedge: `(1/3) * x * y * z`
    pub fn volume(self, size: Vector3) -> f32 {
        let sx = size.x.abs();
        let sy = size.y.abs();
        let sz = size.z.abs();
        match self {
            PartType::Block => sx * sy * sz,
            PartType::Ball => {
                let r = sx.min(sy).min(sz) * 0.5;
                (4.0 / 3.0) * std::f32::consts::PI * r * r * r
            }
            PartType::Cylinder => {
                let r = sy.min(sz) * 0.5;
                std::f32::consts::PI * r * r * sx
            }
            PartType::Wedge => 0.5 * sx * sy * sz,
            PartType::CornerWedge => (1.0 / 3.0) * sx * sy * sz,
        }
    }

    /// Local-space center-of-mass offset from the part's geometric center (`CFrame.Position`),
    /// calibrated 1:1 against Roblox Studio's `AssemblyCenterOfMass`:
    /// - Block, Ball, Cylinder: `(0, 0, 0)`
    /// - Wedge: `(0, -y/6, +z/6)`
    /// - CornerWedge: `(+x/8, -y/4, -z/8)`
    pub fn center_of_mass_local_offset(self, size: Vector3) -> Vector3 {
        match self {
            PartType::Block | PartType::Ball | PartType::Cylinder => Vector3::ZERO,
            PartType::Wedge => Vector3::new(0.0, -size.y / 6.0, size.z / 6.0),
            PartType::CornerWedge => Vector3::new(size.x / 8.0, -size.y / 4.0, -size.z / 8.0),
        }
    }

    /// Principal moments of inertia (Ixx, Iyy, Izz) about the part's center of mass.
    pub fn principal_inertia(self, mass: f32, size: Vector3) -> Vector3 {
        if mass <= 1e-6 {
            return Vector3::ZERO;
        }
        let sx = size.x.abs();
        let sy = size.y.abs();
        let sz = size.z.abs();
        match self {
            PartType::Block | PartType::Wedge | PartType::CornerWedge => {
                let k = mass / 12.0;
                Vector3::new(
                    k * (sy * sy + sz * sz),
                    k * (sx * sx + sz * sz),
                    k * (sx * sx + sy * sy),
                )
            }
            PartType::Ball => {
                let r = sx.min(sy).min(sz) * 0.5;
                let i = 0.4 * mass * r * r;
                Vector3::new(i, i, i)
            }
            PartType::Cylinder => {
                let r = sy.min(sz) * 0.5;
                let r2 = r * r;
                let h2 = sx * sx;
                let ix = 0.5 * mass * r2;
                let iyz = (1.0 / 12.0) * mass * (3.0 * r2 + h2);
                Vector3::new(ix, iyz, iyz)
            }
        }
    }
}

impl Default for PartType {
    fn default() -> Self {
        Self::Block
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EasingStyle {
    Linear,
    Sine,
    Back,
    Quad,
    Quart,
    Quint,
    Bounce,
    Elastic,
    Exponential,
    Circular,
    Cubic,
}

impl Default for EasingStyle {
    fn default() -> Self {
        Self::Quad
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EasingDirection {
    In,
    Out,
    InOut,
}

impl Default for EasingDirection {
    fn default() -> Self {
        Self::Out
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PlaybackState {
    Begin,
    Delayed,
    Playing,
    Paused,
    Completed,
    Cancelled,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self::Begin
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TweenInfo {
    pub time: f64,
    pub easing_style: EasingStyle,
    pub easing_direction: EasingDirection,
    pub repeat_count: i32,
    pub reverses: bool,
    pub delay_time: f64,
}

impl Default for TweenInfo {
    fn default() -> Self {
        Self {
            time: 1.0,
            easing_style: EasingStyle::Quad,
            easing_direction: EasingDirection::Out,
            repeat_count: 0,
            reverses: false,
            delay_time: 0.0,
        }
    }
}

impl TweenInfo {
    pub fn new(
        time: f64,
        easing_style: EasingStyle,
        easing_direction: EasingDirection,
        repeat_count: i32,
        reverses: bool,
        delay_time: f64,
    ) -> Self {
        Self {
            time,
            easing_style,
            easing_direction,
            repeat_count,
            reverses,
            delay_time,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UserInputType {
    MouseButton1,
    MouseButton2,
    MouseButton3,
    MouseWheel,
    MouseMovement,
    Touch,
    Keyboard,
    Focus,
    Accelerometer,
    Gyro,
    Gamepad1,
    Gamepad2,
    TextInput,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UserInputState {
    Begin,
    Change,
    End,
    Cancel,
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeyCode {
    Unknown,
    W,
    A,
    S,
    D,
    E,
    F,
    Q,
    R,
    Space,
    LeftShift,
    RightShift,
    LeftControl,
    Return,
    Escape,
    Tab,
    Up,
    Down,
    Left,
    Right,
    One,
    Two,
    Three,
    Four,
    ButtonA,
    ButtonB,
    ButtonX,
    ButtonY,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InputObject {
    pub user_input_type: UserInputType,
    pub user_input_state: UserInputState,
    pub key_code: KeyCode,
    pub position: Vector3,
    pub delta: Vector3,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CoreGuiType {
    PlayerList,
    Health,
    Backpack,
    Chat,
    All,
    EmotesMenu,
    SelfView,
    Captures,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReverbType {
    NoReverb,
    GenericReverb,
    PaddedCell,
    Room,
    Bathroom,
    LivingRoom,
    StoneRoom,
    Auditorium,
    ConcertHall,
    Cave,
    Arena,
    Hangar,
    CarpettedHallway,
    Hallway,
    StoneCorridor,
    Alley,
    Forest,
    City,
    Mountains,
    Quarry,
    Plain,
    ParkingLot,
    SewerPipe,
    UnderWater,
}

impl Default for ReverbType {
    fn default() -> Self {
        Self::NoReverb
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MessageType {
    MessageOutput,
    MessageInfo,
    MessageWarning,
    MessageError,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ChatVersion {
    LegacyChatService,
    TextChatService,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PathStatus {
    Success,
    NoPath,
    ClosestNoPath,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PathWaypointAction {
    Walk,
    Jump,
    Custom,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PathWaypoint {
    pub position: Vector3,
    pub action: PathWaypointAction,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PropertyValue {
    Nil,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    Vector2(Vector2),
    Vector3(Vector3),
    CFrame(CFrame),
    Color3(Color3),
    BrickColor(BrickColor),
    UDim(UDim),
    UDim2(UDim2),
    NumberRange(NumberRange),
    PhysicalProperties(PhysicalProperties),
    InstanceRef(Option<InstanceId>),
    Array(Vec<PropertyValue>),
    Dictionary(HashMap<String, PropertyValue>),
}

impl PropertyValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(i) => Some(*i),
            Self::Float(f) => Some(*f as i64),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(f) => Some(*f),
            Self::Int(i) => Some(*i as f64),
            _ => None,
        }
    }

    pub fn as_f32(&self) -> Option<f32> {
        self.as_f64().map(|v| v as f32)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn into_string(self) -> Option<String> {
        match self {
            Self::String(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_vector3(&self) -> Option<Vector3> {
        match self {
            Self::Vector3(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_vector2(&self) -> Option<Vector2> {
        match self {
            Self::Vector2(v) => Some(*v),
            _ => None,
        }
    }

    pub fn as_color3(&self) -> Option<Color3> {
        match self {
            Self::Color3(c) => Some(*c),
            _ => None,
        }
    }

    pub fn as_cframe(&self) -> Option<CFrame> {
        match self {
            Self::CFrame(cf) => Some(*cf),
            _ => None,
        }
    }

    pub fn as_udim(&self) -> Option<UDim> {
        match self {
            Self::UDim(u) => Some(*u),
            _ => None,
        }
    }

    pub fn as_udim2(&self) -> Option<UDim2> {
        match self {
            Self::UDim2(u) => Some(*u),
            _ => None,
        }
    }

    pub fn as_physical_properties(&self) -> Option<PhysicalProperties> {
        match self {
            Self::PhysicalProperties(pp) => Some(*pp),
            _ => None,
        }
    }

    pub fn lerp(&self, goal: &Self, alpha: f32) -> Option<Self> {
        match (self, goal) {
            (Self::Float(a), Self::Float(b)) => Some(Self::Float(a + (b - a) * (alpha as f64))),
            (Self::Int(a), Self::Int(b)) => {
                let v = (*a as f64) + ((*b - *a) as f64) * (alpha as f64);
                Some(Self::Int(v.round() as i64))
            }
            (Self::Vector2(a), Self::Vector2(b)) => Some(Self::Vector2(a.lerp(*b, alpha))),
            (Self::Vector3(a), Self::Vector3(b)) => Some(Self::Vector3(a.lerp(*b, alpha))),
            (Self::Color3(a), Self::Color3(b)) => Some(Self::Color3(a.lerp(*b, alpha))),
            (Self::UDim2(a), Self::UDim2(b)) => Some(Self::UDim2(a.lerp(*b, alpha))),
            (Self::CFrame(a), Self::CFrame(b)) => Some(Self::CFrame(a.lerp(b, alpha))),
            _ => None,
        }
    }
}

impl From<bool> for PropertyValue {
    fn from(v: bool) -> Self {
        Self::Bool(v)
    }
}

impl From<i64> for PropertyValue {
    fn from(v: i64) -> Self {
        Self::Int(v)
    }
}

impl From<i32> for PropertyValue {
    fn from(v: i32) -> Self {
        Self::Int(v as i64)
    }
}

impl From<f64> for PropertyValue {
    fn from(v: f64) -> Self {
        Self::Float(v)
    }
}

impl From<f32> for PropertyValue {
    fn from(v: f32) -> Self {
        Self::Float(v as f64)
    }
}

impl From<&str> for PropertyValue {
    fn from(v: &str) -> Self {
        Self::String(v.to_string())
    }
}

impl From<String> for PropertyValue {
    fn from(v: String) -> Self {
        Self::String(v)
    }
}

impl From<Vector3> for PropertyValue {
    fn from(v: Vector3) -> Self {
        Self::Vector3(v)
    }
}

impl From<Vector2> for PropertyValue {
    fn from(v: Vector2) -> Self {
        Self::Vector2(v)
    }
}

impl From<Color3> for PropertyValue {
    fn from(v: Color3) -> Self {
        Self::Color3(v)
    }
}

impl From<CFrame> for PropertyValue {
    fn from(v: CFrame) -> Self {
        Self::CFrame(v)
    }
}

impl From<UDim> for PropertyValue {
    fn from(v: UDim) -> Self {
        Self::UDim(v)
    }
}

impl From<UDim2> for PropertyValue {
    fn from(v: UDim2) -> Self {
        Self::UDim2(v)
    }
}

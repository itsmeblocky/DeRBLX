use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::ops::{Add, Div, Mul, Neg, Sub};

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

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn magnitude(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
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

impl Sub for Vector3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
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
    Plastic,
    SmoothPlastic,
    Wood,
    Slate,
    Concrete,
    CorrodedMetal,
    DiamondPlate,
    Foil,
    Grass,
    Ice,
    Marble,
    Granite,
    Brick,
    Pebble,
    Sand,
    Fabric,
    Metal,
    WoodPlanks,
    Cobblestone,
    Neon,
    Glass,
    ForceField,
    Water,
}

impl Default for Material {
    fn default() -> Self {
        Self::Plastic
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
    UDim2(UDim2),
    NumberRange(NumberRange),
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

    pub fn as_udim2(&self) -> Option<UDim2> {
        match self {
            Self::UDim2(u) => Some(*u),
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

impl From<UDim2> for PropertyValue {
    fn from(v: UDim2) -> Self {
        Self::UDim2(v)
    }
}

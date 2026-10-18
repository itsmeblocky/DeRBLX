use crate::datamodel::DataModel;
use crate::instance::InstanceTree;
use crate::types::{CFrame, Color3, InstanceId, KeyCode, PropertyValue, Vector3};
use derblx_parser::RbxlxParser;

/// Embedded XML of `playermodules.xml` containing the full Roblox R15 `Animate` LocalScript
/// and all of its child `StringValue` -> `Animation` -> `NumberValue (Weight)` and `PlayEmote` instances.
pub const PLAYERMODULES_XML: &str = include_str!("../../playermodules.xml");

/// Standard Roblox `StarterPlayerScripts/PlayerScriptsLoader` LocalScript source.
pub const PLAYER_SCRIPTS_LOADER_SOURCE: &str = r#"-- PlayerScriptsLoader (StarterPlayerScripts)
local Players = game:GetService("Players")
local LocalPlayer = Players.LocalPlayer
local PlayerModule = require(script.Parent:WaitForChild("PlayerModule"))
local controls = PlayerModule:GetControls()
local cameras = PlayerModule:GetCameras()
controls:Enable(true)
return PlayerModule
"#;

/// Standard Roblox `StarterPlayerScripts/PlayerModule` ModuleScript source.
pub const PLAYER_MODULE_SOURCE: &str = r#"-- PlayerModule (StarterPlayerScripts.PlayerModule)
local PlayerModule = {}
PlayerModule.__index = PlayerModule

local ControlModule = require(script:WaitForChild("ControlModule"))
local CameraModule = require(script:WaitForChild("CameraModule"))

function PlayerModule.new()
	local self = setmetatable({}, PlayerModule)
	self.controls = ControlModule.new()
	self.cameras = CameraModule.new()
	return self
end

function PlayerModule:GetControls()
	return self.controls
end

function PlayerModule:GetCameras()
	return self.cameras
end

function PlayerModule:GetClickToMoveController()
	return self.controls:GetClickToMoveController()
end

return PlayerModule.new()
"#;

/// Full Humanoid `ControlModule` (`StarterPlayerScripts.PlayerModule.ControlModule`) Luau source.
pub const CONTROL_MODULE_SOURCE: &str = r#"-- ControlModule (StarterPlayerScripts.PlayerModule.ControlModule)
local Players = game:GetService("Players")
local RunService = game:GetService("RunService")
local UserInputService = game:GetService("UserInputService")
local Workspace = game:GetService("Workspace")

local Keyboard = require(script:WaitForChild("Keyboard"))
local Gamepad = require(script:WaitForChild("Gamepad"))
local TouchJump = require(script:WaitForChild("TouchJump"))
local ClickToMoveController = require(script:WaitForChild("ClickToMoveController"))
local VehicleController = require(script:WaitForChild("VehicleController"))

local ControlModule = {}
ControlModule.__index = ControlModule

function ControlModule.new()
	local self = setmetatable({}, ControlModule)
	self.controllers = {
		keyboard = Keyboard.new(2000),
		gamepad = Gamepad.new(2000),
		touchJump = TouchJump.new(),
		clickToMove = ClickToMoveController.new(),
		vehicle = VehicleController.new(2000),
	}
	self.activeController = self.controllers.keyboard
	self.controlsEnabled = true
	self.humanoid = nil
	self.moveFunction = function(player, walkDirection, relativeToCamera)
		if player and player.Character then
			local hum = player.Character:FindFirstChildOfClass("Humanoid")
			if hum then
				hum:Move(walkDirection, relativeToCamera)
			end
		end
	end

	RunService:BindToRenderStep("controlModuleStep", 200, function(dt)
		self:OnRenderStepped(dt)
	end)
	return self
end

function ControlModule:GetMoveVector()
	if not self.controlsEnabled or not self.activeController then
		return Vector3.new(0, 0, 0)
	end
	return self.activeController:GetMoveVector()
end

function ControlModule:GetActiveController()
	return self.activeController
end

function ControlModule:GetClickToMoveController()
	return self.controllers.clickToMove
end

function ControlModule:Enable(enable)
	if enable == nil then
		enable = true
	end
	self.controlsEnabled = enable
	if self.activeController then
		self.activeController:Enable(enable)
	end
end

function ControlModule:Disable()
	self:Enable(false)
end

function ControlModule:CalculateRawMoveVector(humanoid, cameraRelativeMoveVector)
	local camera = Workspace.CurrentCamera
	if not camera then
		return cameraRelativeMoveVector
	end
	local cframe = camera.CFrame
	local look = cframe.LookVector
	local right = cframe.RightVector
	local flatLook = Vector3.new(look.X, 0, look.Z)
	if flatLook.Magnitude > 0.001 then
		flatLook = flatLook.Unit
	end
	local flatRight = Vector3.new(right.X, 0, right.Z)
	if flatRight.Magnitude > 0.001 then
		flatRight = flatRight.Unit
	end
	return flatRight * cameraRelativeMoveVector.X - flatLook * cameraRelativeMoveVector.Z
end

function ControlModule:OnRenderStepped(dt)
	if not self.controlsEnabled or not self.activeController then
		return
	end
	local localPlayer = Players.LocalPlayer
	if not localPlayer or not localPlayer.Character then
		return
	end
	local humanoid = localPlayer.Character:FindFirstChildOfClass("Humanoid")
	if not humanoid then
		return
	end
	local moveVector = self.activeController:GetMoveVector()
	local isJumping = self.activeController:GetIsJumping()
	local worldMove = self:CalculateRawMoveVector(humanoid, moveVector)
	humanoid:Move(worldMove, false)
	humanoid.Jump = isJumping
end

return ControlModule
"#;

/// Full `Keyboard` Humanoid Movement Controller (`ControlModule.Keyboard`) Luau source.
pub const KEYBOARD_CONTROLLER_SOURCE: &str = r#"-- Keyboard Humanoid Controller (ControlModule.Keyboard)
local ContextActionService = game:GetService("ContextActionService")
local UserInputService = game:GetService("UserInputService")

local Keyboard = {}
Keyboard.__index = Keyboard

function Keyboard.new(CONTROL_ACTION_PRIORITY)
	local self = setmetatable({}, Keyboard)
	self.CONTROL_ACTION_PRIORITY = CONTROL_ACTION_PRIORITY or 2000
	self.enabled = false
	self.forwardValue = 0
	self.backwardValue = 0
	self.leftValue = 0
	self.rightValue = 0
	self.jumpRequested = false
	self.isJumping = false
	self.moveVector = Vector3.new(0, 0, 0)
	return self
end

function Keyboard:Enable(enable)
	if enable == self.enabled then
		return true
	end
	self.forwardValue = 0
	self.backwardValue = 0
	self.leftValue = 0
	self.rightValue = 0
	self.moveVector = Vector3.new(0, 0, 0)
	self.jumpRequested = false
	self:UpdateJump()
	if enable then
		self:BindContextActions()
	else
		self:UnbindContextActions()
	end
	self.enabled = enable
	return true
end

function Keyboard:UpdateMovement(inputState)
	if inputState == Enum.UserInputState.Cancel then
		self.moveVector = Vector3.new(0, 0, 0)
	else
		self.moveVector = Vector3.new(
			self.leftValue + self.rightValue,
			0,
			self.forwardValue + self.backwardValue
		)
	end
end

function Keyboard:UpdateJump()
	self.isJumping = self.jumpRequested
end

function Keyboard:GetMoveVector()
	return self.moveVector
end

function Keyboard:GetIsJumping()
	return self.isJumping
end

function Keyboard:BindContextActions()
	local handleMoveForward = function(actionName, inputState, inputObject)
		self.forwardValue = (inputState == Enum.UserInputState.Begin) and -1 or 0
		self:UpdateMovement(inputState)
		return Enum.ContextActionResult.Pass
	end
	local handleMoveBackward = function(actionName, inputState, inputObject)
		self.backwardValue = (inputState == Enum.UserInputState.Begin) and 1 or 0
		self:UpdateMovement(inputState)
		return Enum.ContextActionResult.Pass
	end
	local handleMoveLeft = function(actionName, inputState, inputObject)
		self.leftValue = (inputState == Enum.UserInputState.Begin) and -1 or 0
		self:UpdateMovement(inputState)
		return Enum.ContextActionResult.Pass
	end
	local handleMoveRight = function(actionName, inputState, inputObject)
		self.rightValue = (inputState == Enum.UserInputState.Begin) and 1 or 0
		self:UpdateMovement(inputState)
		return Enum.ContextActionResult.Pass
	end
	local handleJumpAction = function(actionName, inputState, inputObject)
		self.jumpRequested = (inputState == Enum.UserInputState.Begin)
		self:UpdateJump()
		return Enum.ContextActionResult.Pass
	end

	ContextActionService:BindActionAtPriority("moveForwardAction", handleMoveForward, false,
		self.CONTROL_ACTION_PRIORITY, Enum.KeyCode.W, Enum.KeyCode.Up)
	ContextActionService:BindActionAtPriority("moveBackwardAction", handleMoveBackward, false,
		self.CONTROL_ACTION_PRIORITY, Enum.KeyCode.S, Enum.KeyCode.Down)
	ContextActionService:BindActionAtPriority("moveLeftAction", handleMoveLeft, false,
		self.CONTROL_ACTION_PRIORITY, Enum.KeyCode.A, Enum.KeyCode.Left)
	ContextActionService:BindActionAtPriority("moveRightAction", handleMoveRight, false,
		self.CONTROL_ACTION_PRIORITY, Enum.KeyCode.D, Enum.KeyCode.Right)
	ContextActionService:BindActionAtPriority("jumpAction", handleJumpAction, false,
		self.CONTROL_ACTION_PRIORITY, Enum.KeyCode.Space)
end

function Keyboard:UnbindContextActions()
	ContextActionService:UnbindAction("moveForwardAction")
	ContextActionService:UnbindAction("moveBackwardAction")
	ContextActionService:UnbindAction("moveLeftAction")
	ContextActionService:UnbindAction("moveRightAction")
	ContextActionService:UnbindAction("jumpAction")
end

return Keyboard
"#;

/// `Gamepad` Humanoid Controller (`ControlModule.Gamepad`) Luau source.
pub const GAMEPAD_CONTROLLER_SOURCE: &str = r#"-- Gamepad Humanoid Controller (ControlModule.Gamepad)
local Gamepad = {}
Gamepad.__index = Gamepad

function Gamepad.new(priority)
	local self = setmetatable({}, Gamepad)
	self.CONTROL_ACTION_PRIORITY = priority or 2000
	self.enabled = false
	self.moveVector = Vector3.new(0, 0, 0)
	self.isJumping = false
	return self
end

function Gamepad:Enable(enable)
	self.enabled = enable
	if not enable then
		self.moveVector = Vector3.new(0, 0, 0)
		self.isJumping = false
	end
	return true
end

function Gamepad:GetMoveVector()
	return self.moveVector
end

function Gamepad:GetIsJumping()
	return self.isJumping
end

return Gamepad
"#;

/// `TouchJump` Humanoid Controller (`ControlModule.TouchJump`) Luau source.
pub const TOUCH_JUMP_SOURCE: &str = r#"-- TouchJump Humanoid Controller (ControlModule.TouchJump)
local TouchJump = {}
TouchJump.__index = TouchJump

function TouchJump.new()
	local self = setmetatable({}, TouchJump)
	self.enabled = false
	self.isJumping = false
	return self
end

function TouchJump:Enable(enable)
	self.enabled = enable
	if not enable then
		self.isJumping = false
	end
end

function TouchJump:GetIsJumping()
	return self.isJumping
end

return TouchJump
"#;

/// `ClickToMoveController` (`ControlModule.ClickToMoveController`) Luau source.
pub const CLICK_TO_MOVE_SOURCE: &str = r#"-- ClickToMoveController (ControlModule.ClickToMoveController)
local Players = game:GetService("Players")
local PathfindingService = game:GetService("PathfindingService")

local ClickToMove = {}
ClickToMove.__index = ClickToMove

function ClickToMove.new()
	local self = setmetatable({}, ClickToMove)
	self.enabled = false
	self.targetDestination = nil
	return self
end

function ClickToMove:Enable(enable)
	self.enabled = enable
end

function ClickToMove:MoveTo(destination)
	self.targetDestination = destination
	local localPlayer = Players.LocalPlayer
	if localPlayer and localPlayer.Character then
		local humanoid = localPlayer.Character:FindFirstChildOfClass("Humanoid")
		if humanoid then
			humanoid:MoveTo(destination)
		end
	end
end

return ClickToMove
"#;

/// `VehicleController` (`ControlModule.VehicleController`) Luau source.
pub const VEHICLE_CONTROLLER_SOURCE: &str = r#"-- VehicleController (ControlModule.VehicleController)
local VehicleController = {}
VehicleController.__index = VehicleController

function VehicleController.new(priority)
	local self = setmetatable({}, VehicleController)
	self.CONTROL_ACTION_PRIORITY = priority or 2000
	self.enabled = false
	self.throttle = 0
	self.steer = 0
	return self
end

function VehicleController:Enable(enable, vehicleSeat)
	self.enabled = enable
	self.vehicleSeat = vehicleSeat
end

return VehicleController
"#;

/// `CameraModule` (`StarterPlayerScripts.PlayerModule.CameraModule`) Luau source.
pub const CAMERA_MODULE_SOURCE: &str = r#"-- CameraModule (StarterPlayerScripts.PlayerModule.CameraModule)
local ClassicCamera = require(script:WaitForChild("ClassicCamera"))
local MouseLockController = require(script:WaitForChild("MouseLockController"))
local Poppercam = require(script:WaitForChild("Poppercam"))
local ZoomController = require(script:WaitForChild("ZoomController"))

local CameraModule = {}
CameraModule.__index = CameraModule

function CameraModule.new()
	local self = setmetatable({}, CameraModule)
	self.activeCameraController = ClassicCamera.new()
	self.activeMouseLockController = MouseLockController.new()
	self.activeOcclusionModule = Poppercam.new()
	self.zoomController = ZoomController.new()
	return self
end

function CameraModule:GetCameraMovementModeFromSettings()
	return "Classic"
end

function CameraModule:Update(dt)
	if self.activeCameraController then
		self.activeCameraController:Update(dt)
	end
end

return CameraModule
"#;

/// `ClassicCamera` (`CameraModule.ClassicCamera`) Luau source.
pub const CLASSIC_CAMERA_SOURCE: &str = r#"-- ClassicCamera (CameraModule.ClassicCamera)
local Players = game:GetService("Players")
local Workspace = game:GetService("Workspace")

local ClassicCamera = {}
ClassicCamera.__index = ClassicCamera

function ClassicCamera.new()
	local self = setmetatable({}, ClassicCamera)
	self.zoomDistance = 12.5
	self.minZoom = 0.5
	self.maxZoom = 128.0
	self.yaw = 0.0
	self.pitch = -0.25
	return self
end

function ClassicCamera:GetSubjectPosition()
	local player = Players.LocalPlayer
	if player and player.Character then
		local head = player.Character:FindFirstChild("Head")
		if head then
			return head.Position
		end
		local hrp = player.Character:FindFirstChild("HumanoidRootPart")
		if hrp then
			return hrp.Position + Vector3.new(0, 1.5, 0)
		end
	end
	return Vector3.new(0, 5, 0)
end

function ClassicCamera:Update(dt)
	local cam = Workspace.CurrentCamera
	if not cam then
		return
	end
	local subjectPos = self:GetSubjectPosition()
	local offset = Vector3.new(
		math.sin(self.yaw) * math.cos(self.pitch) * self.zoomDistance,
		-math.sin(self.pitch) * self.zoomDistance,
		math.cos(self.yaw) * math.cos(self.pitch) * self.zoomDistance
	)
	cam.CFrame = CFrame.lookAt(subjectPos + offset, subjectPos)
end

return ClassicCamera
"#;

/// `MouseLockController` (`CameraModule.MouseLockController`) Luau source.
pub const MOUSE_LOCK_SOURCE: &str = r#"-- MouseLockController (CameraModule.MouseLockController)
local MouseLockController = {}
MouseLockController.__index = MouseLockController

function MouseLockController.new()
	local self = setmetatable({}, MouseLockController)
	self.isMouseLocked = false
	self.offset = Vector3.new(1.75, 0, 0)
	return self
end

function MouseLockController:GetIsMouseLocked()
	return self.isMouseLocked
end

function MouseLockController:GetMouseLockOffset()
	return self.offset
end

return MouseLockController
"#;

/// `Poppercam` (`CameraModule.Poppercam`) Luau source.
pub const POPPERCAM_SOURCE: &str = r#"-- Poppercam Camera Occlusion Module (CameraModule.Poppercam)
local Poppercam = {}
Poppercam.__index = Poppercam

function Poppercam.new()
	return setmetatable({}, Poppercam)
end

function Poppercam:Update(dt, desiredCameraCFrame, focusCFrame)
	return desiredCameraCFrame
end

return Poppercam
"#;

/// `ZoomController` (`CameraModule.ZoomController`) Luau source.
pub const ZOOM_CONTROLLER_SOURCE: &str = r#"-- ZoomController (CameraModule.ZoomController)
local ZoomController = {}
ZoomController.__index = ZoomController

function ZoomController.new()
	local self = setmetatable({}, ZoomController)
	self.zoom = 12.5
	return self
end

function ZoomController:GetZoomRadius()
	return self.zoom
end

return ZoomController
"#;

/// `RbxCharacterSounds` (`StarterPlayerScripts.RbxCharacterSounds`) LocalScript source.
pub const RBX_CHARACTER_SOUNDS_SOURCE: &str = r#"-- RbxCharacterSounds (StarterPlayerScripts)
local Players = game:GetService("Players")
local SoundService = game:GetService("SoundService")

local SOUND_DATA = {
	Climbing = { SoundId = "rbxasset://sounds/action_footsteps_plastic.mp3", Looped = true },
	Died = { SoundId = "rbxasset://sounds/uuhhh.mp3" },
	FreeFalling = { SoundId = "rbxasset://sounds/action_falling.mp3", Looped = true },
	GettingUp = { SoundId = "rbxasset://sounds/action_get_up.mp3" },
	Jumping = { SoundId = "rbxasset://sounds/action_jump.mp3" },
	Landing = { SoundId = "rbxasset://sounds/action_jump_land.mp3" },
	Running = { SoundId = "rbxasset://sounds/action_footsteps_plastic.mp3", Looped = true, Pitch = 1.85 },
	Splash = { SoundId = "rbxasset://sounds/impact_water.mp3" },
	Swimming = { SoundId = "rbxasset://sounds/action_swim.mp3", Looped = true, Pitch = 1.6 },
}

return SOUND_DATA
"#;

/// Standard Roblox `StarterCharacterScripts/Health` Script source.
pub const HEALTH_SCRIPT_SOURCE: &str = r#"-- Gradually regenerates the Humanoid's Health over time (1% MaxHealth per second).
local REGEN_RATE = 1 / 100
local REGEN_STEP = 1

local Character = script.Parent
local Humanoid = Character:WaitForChild("Humanoid")

while true do
	while Humanoid.Health < Humanoid.MaxHealth do
		local dt = wait(REGEN_STEP)
		local dh = dt * REGEN_RATE * Humanoid.MaxHealth
		Humanoid.Health = math.min(Humanoid.Health + dh, Humanoid.MaxHealth)
	end
	Humanoid.HealthChanged:Wait()
end
"#;

/// Runtime state of the active LocalPlayer's R15 Character & Humanoid Controller.
#[derive(Debug, Clone)]
pub struct HumanoidControllerState {
    pub character_id: Option<InstanceId>,
    pub humanoid_id: Option<InstanceId>,
    pub root_part_id: Option<InstanceId>,
    pub position: Vector3,
    pub velocity: Vector3,
    pub yaw: f32,
    pub grounded: bool,
    pub current_state: String,
    pub active_pose: String,
    pub active_animation_id: String,
    pub anim_time: f32,
    pub walk_speed: f32,
    pub jump_power: f32,
    pub jump_height: f32,
    pub use_jump_power: bool,
    pub hip_height: f32,
    pub auto_rotate: bool,
    pub move_to_target: Option<Vector3>,
    pub scripted_move_dir: Vector3,
    pub scripted_move_camera_relative: bool,
    pub camera_follow_enabled: bool,
}

impl Default for HumanoidControllerState {
    fn default() -> Self {
        Self {
            character_id: None,
            humanoid_id: None,
            root_part_id: None,
            position: Vector3::new(0.0, 5.0, 14.0),
            velocity: Vector3::ZERO,
            yaw: 0.0,
            grounded: true,
            current_state: "Running".to_string(),
            active_pose: "Standing".to_string(),
            active_animation_id: "http://www.roblox.com/asset/?id=507766388".to_string(),
            anim_time: 0.0,
            walk_speed: 16.0,
            jump_power: 50.0,
            jump_height: 7.2,
            use_jump_power: true,
            hip_height: 2.0,
            auto_rotate: true,
            move_to_target: None,
            scripted_move_dir: Vector3::ZERO,
            scripted_move_camera_relative: false,
            camera_follow_enabled: true,
        }
    }
}

/// Spawns a complete R15 Character model (`HumanoidRootPart`, `LowerTorso`, `UpperTorso`, `Head`,
/// `LeftUpperArm`, `LeftLowerArm`, `LeftHand`, `RightUpperArm`, `RightLowerArm`, `RightHand`,
/// `LeftUpperLeg`, `LeftLowerLeg`, `LeftFoot`, `RightUpperLeg`, `RightLowerLeg`, `RightFoot`,
/// `Humanoid`, `Animator`) inside `workspace_id`.
pub fn build_r15_character_rig(
    tree: &mut InstanceTree,
    workspace_id: InstanceId,
    player_name: &str,
    spawn_pos: Vector3,
) -> (InstanceId, InstanceId, InstanceId) {
    let char_model = tree.create_instance("Model", player_name.to_string(), Some(workspace_id));

    let yellow = Color3::from_rgb(245, 205, 48); // Bright yellow (Head & Arms)
    let blue = Color3::from_rgb(13, 105, 172); // Bright blue (Torso)
    let green = Color3::from_rgb(164, 189, 71); // Br. yellowish green (Legs)

    let make_limb = |tree: &mut InstanceTree,
                     name: &str,
                     size: Vector3,
                     offset: Vector3,
                     color: Color3,
                     transparency: f32,
                     shape: &str|
     -> InstanceId {
        let part_id = tree.create_instance("Part", name, Some(char_model));
        let pos = spawn_pos + offset;
        if let Some(inst) = tree.get_mut(part_id) {
            inst.set_property("Size", PropertyValue::Vector3(size));
            inst.set_property("Position", PropertyValue::Vector3(pos));
            inst.set_property("CFrame", PropertyValue::CFrame(CFrame::from_position(pos)));
            inst.set_property("Color", PropertyValue::Color3(color));
            inst.set_property("Anchored", PropertyValue::Bool(true));
            inst.set_property("CanCollide", PropertyValue::Bool(false));
            inst.set_property("Transparency", PropertyValue::Float(transparency as f64));
            inst.set_property("Material", PropertyValue::String("SmoothPlastic".to_string()));
            inst.set_property("Shape", PropertyValue::String(shape.to_string()));
        }
        part_id
    };

    // HumanoidRootPart (invisible physics root)
    let hrp_id = make_limb(
        tree,
        "HumanoidRootPart",
        Vector3::new(2.0, 2.0, 1.0),
        Vector3::ZERO,
        blue,
        1.0,
        "Block",
    );

    // Torso
    let _lower_torso = make_limb(
        tree,
        "LowerTorso",
        Vector3::new(1.8, 0.5, 1.0),
        Vector3::new(0.0, -0.75, 0.0),
        blue,
        0.0,
        "Block",
    );
    let _upper_torso = make_limb(
        tree,
        "UpperTorso",
        Vector3::new(2.0, 1.5, 1.0),
        Vector3::new(0.0, 0.25, 0.0),
        blue,
        0.0,
        "Block",
    );

    // Head
    let _head = make_limb(
        tree,
        "Head",
        Vector3::new(1.25, 1.25, 1.25),
        Vector3::new(0.0, 1.65, 0.0),
        yellow,
        0.0,
        "Block",
    );

    // Left Arm (Upper, Lower, Hand)
    let _l_upper_arm = make_limb(
        tree,
        "LeftUpperArm",
        Vector3::new(0.85, 0.9, 0.85),
        Vector3::new(-1.45, 0.5, 0.0),
        yellow,
        0.0,
        "Block",
    );
    let _l_lower_arm = make_limb(
        tree,
        "LeftLowerArm",
        Vector3::new(0.85, 0.8, 0.85),
        Vector3::new(-1.45, -0.35, 0.0),
        yellow,
        0.0,
        "Block",
    );
    let _l_hand = make_limb(
        tree,
        "LeftHand",
        Vector3::new(0.85, 0.3, 0.85),
        Vector3::new(-1.45, -0.9, 0.0),
        yellow,
        0.0,
        "Block",
    );

    // Right Arm (Upper, Lower, Hand)
    let _r_upper_arm = make_limb(
        tree,
        "RightUpperArm",
        Vector3::new(0.85, 0.9, 0.85),
        Vector3::new(1.45, 0.5, 0.0),
        yellow,
        0.0,
        "Block",
    );
    let _r_lower_arm = make_limb(
        tree,
        "RightLowerArm",
        Vector3::new(0.85, 0.8, 0.85),
        Vector3::new(1.45, -0.35, 0.0),
        yellow,
        0.0,
        "Block",
    );
    let _r_hand = make_limb(
        tree,
        "RightHand",
        Vector3::new(0.85, 0.3, 0.85),
        Vector3::new(1.45, -0.9, 0.0),
        yellow,
        0.0,
        "Block",
    );

    // Left Leg (Upper, Lower, Foot)
    let _l_upper_leg = make_limb(
        tree,
        "LeftUpperLeg",
        Vector3::new(0.9, 0.9, 0.9),
        Vector3::new(-0.5, -1.45, 0.0),
        green,
        0.0,
        "Block",
    );
    let _l_lower_leg = make_limb(
        tree,
        "LeftLowerLeg",
        Vector3::new(0.9, 0.8, 0.9),
        Vector3::new(-0.5, -2.3, 0.0),
        green,
        0.0,
        "Block",
    );
    let _l_foot = make_limb(
        tree,
        "LeftFoot",
        Vector3::new(0.9, 0.3, 1.0),
        Vector3::new(-0.5, -2.85, 0.0),
        green,
        0.0,
        "Block",
    );

    // Right Leg (Upper, Lower, Foot)
    let _r_upper_leg = make_limb(
        tree,
        "RightUpperLeg",
        Vector3::new(0.9, 0.9, 0.9),
        Vector3::new(0.5, -1.45, 0.0),
        green,
        0.0,
        "Block",
    );
    let _r_lower_leg = make_limb(
        tree,
        "RightLowerLeg",
        Vector3::new(0.9, 0.8, 0.9),
        Vector3::new(0.5, -2.3, 0.0),
        green,
        0.0,
        "Block",
    );
    let _r_foot = make_limb(
        tree,
        "RightFoot",
        Vector3::new(0.9, 0.3, 1.0),
        Vector3::new(0.5, -2.85, 0.0),
        green,
        0.0,
        "Block",
    );

    let humanoid_id = tree.create_instance("Humanoid", "Humanoid", Some(char_model));
    if let Some(hum_inst) = tree.get_mut(humanoid_id) {
        hum_inst.set_property("Health", PropertyValue::Float(100.0));
        hum_inst.set_property("MaxHealth", PropertyValue::Float(100.0));
        hum_inst.set_property("WalkSpeed", PropertyValue::Float(16.0));
        hum_inst.set_property("JumpPower", PropertyValue::Float(50.0));
        hum_inst.set_property("JumpHeight", PropertyValue::Float(7.2));
        hum_inst.set_property("UseJumpPower", PropertyValue::Bool(true));
        hum_inst.set_property("HipHeight", PropertyValue::Float(2.0));
        hum_inst.set_property("AutoRotate", PropertyValue::Bool(true));
        hum_inst.set_property("Jump", PropertyValue::Bool(false));
        hum_inst.set_property("Sit", PropertyValue::Bool(false));
        hum_inst.set_property("PlatformStand", PropertyValue::Bool(false));
        hum_inst.set_property("MoveDirection", PropertyValue::Vector3(Vector3::ZERO));
        hum_inst.set_property("RigType", PropertyValue::String("R15".to_string()));
        hum_inst.set_property("State", PropertyValue::String("Running".to_string()));
        hum_inst.set_property("Pose", PropertyValue::String("Standing".to_string()));
        hum_inst.set_property(
            "ActiveAnimationId",
            PropertyValue::String("http://www.roblox.com/asset/?id=507766388".to_string()),
        );
    }

    let _animator_id = tree.create_instance("Animator", "Animator", Some(humanoid_id));

    if let Some(model_inst) = tree.get_mut(char_model) {
        model_inst.set_property("PrimaryPart", PropertyValue::InstanceRef(Some(hrp_id)));
        model_inst.set_property("Scale", PropertyValue::Float(1.0));
    }

    (char_model, humanoid_id, hrp_id)
}

impl DataModel {
    /// Populates `StarterCharacterScripts` (with the `Animate` LocalScript & children from
    /// `playermodules.xml` + `Health` Script) and `StarterPlayerScripts` (with `PlayerScriptsLoader`,
    /// `PlayerModule`, `ControlModule`, `Keyboard`, `Gamepad`, `TouchJump`, `ClickToMoveController`,
    /// `VehicleController`, `CameraModule`, `ClassicCamera`, `MouseLockController`, `Poppercam`,
    /// `ZoomController`, and `RbxCharacterSounds`).
    pub fn populate_default_player_scripts(&mut self) {
        let scs_id = self.starter_character_scripts.instance_id;
        let sps_id = self.starter_player_scripts.instance_id;

        // 1. Populate StarterCharacterScripts with Animate (from playermodules.xml) + Health
        if self.tree.find_first_child(scs_id, "Animate", false).is_none() {
            if let Ok(doc) = RbxlxParser::parse_str(PLAYERMODULES_XML) {
                for top_item in &doc.items {
                    if top_item.class_name == "Folder" {
                        for child in &top_item.children {
                            self.import_parsed_Hierarchy_into(child, scs_id);
                        }
                    } else {
                        self.import_parsed_Hierarchy_into(top_item, scs_id);
                    }
                }
            }
        }

        if self.tree.find_first_child(scs_id, "Health", false).is_none() {
            let health_id = self.tree.create_instance("Script", "Health", Some(scs_id));
            self.set_property(
                health_id,
                "Source",
                PropertyValue::String(HEALTH_SCRIPT_SOURCE.to_string()),
            );
        }

        // 2. Populate StarterPlayerScripts with PlayerScriptsLoader, PlayerModule, and RbxCharacterSounds
        if self
            .tree
            .find_first_child(sps_id, "PlayerScriptsLoader", false)
            .is_none()
        {
            let loader_id =
                self.tree
                    .create_instance("LocalScript", "PlayerScriptsLoader", Some(sps_id));
            self.set_property(
                loader_id,
                "Source",
                PropertyValue::String(PLAYER_SCRIPTS_LOADER_SOURCE.to_string()),
            );
        }

        if self
            .tree
            .find_first_child(sps_id, "RbxCharacterSounds", false)
            .is_none()
        {
            let sounds_id =
                self.tree
                    .create_instance("LocalScript", "RbxCharacterSounds", Some(sps_id));
            self.set_property(
                sounds_id,
                "Source",
                PropertyValue::String(RBX_CHARACTER_SOUNDS_SOURCE.to_string()),
            );
        }

        if self
            .tree
            .find_first_child(sps_id, "PlayerModule", false)
            .is_none()
        {
            let pm_id = self
                .tree
                .create_instance("ModuleScript", "PlayerModule", Some(sps_id));
            self.set_property(
                pm_id,
                "Source",
                PropertyValue::String(PLAYER_MODULE_SOURCE.to_string()),
            );

            // ControlModule + child humanoid controllers
            let cm_id =
                self.tree
                    .create_instance("ModuleScript", "ControlModule", Some(pm_id));
            self.set_property(
                cm_id,
                "Source",
                PropertyValue::String(CONTROL_MODULE_SOURCE.to_string()),
            );

            let kb_id = self
                .tree
                .create_instance("ModuleScript", "Keyboard", Some(cm_id));
            self.set_property(
                kb_id,
                "Source",
                PropertyValue::String(KEYBOARD_CONTROLLER_SOURCE.to_string()),
            );

            let gp_id = self
                .tree
                .create_instance("ModuleScript", "Gamepad", Some(cm_id));
            self.set_property(
                gp_id,
                "Source",
                PropertyValue::String(GAMEPAD_CONTROLLER_SOURCE.to_string()),
            );

            let tj_id = self
                .tree
                .create_instance("ModuleScript", "TouchJump", Some(cm_id));
            self.set_property(
                tj_id,
                "Source",
                PropertyValue::String(TOUCH_JUMP_SOURCE.to_string()),
            );

            let ctm_id = self.tree.create_instance(
                "ModuleScript",
                "ClickToMoveController",
                Some(cm_id),
            );
            self.set_property(
                ctm_id,
                "Source",
                PropertyValue::String(CLICK_TO_MOVE_SOURCE.to_string()),
            );

            let vc_id =
                self.tree
                    .create_instance("ModuleScript", "VehicleController", Some(cm_id));
            self.set_property(
                vc_id,
                "Source",
                PropertyValue::String(VEHICLE_CONTROLLER_SOURCE.to_string()),
            );

            // CameraModule + child camera controllers
            let cam_mod_id =
                self.tree
                    .create_instance("ModuleScript", "CameraModule", Some(pm_id));
            self.set_property(
                cam_mod_id,
                "Source",
                PropertyValue::String(CAMERA_MODULE_SOURCE.to_string()),
            );

            let classic_id =
                self.tree
                    .create_instance("ModuleScript", "ClassicCamera", Some(cam_mod_id));
            self.set_property(
                classic_id,
                "Source",
                PropertyValue::String(CLASSIC_CAMERA_SOURCE.to_string()),
            );

            let mlock_id = self.tree.create_instance(
                "ModuleScript",
                "MouseLockController",
                Some(cam_mod_id),
            );
            self.set_property(
                mlock_id,
                "Source",
                PropertyValue::String(MOUSE_LOCK_SOURCE.to_string()),
            );

            let popper_id =
                self.tree
                    .create_instance("ModuleScript", "Poppercam", Some(cam_mod_id));
            self.set_property(
                popper_id,
                "Source",
                PropertyValue::String(POPPERCAM_SOURCE.to_string()),
            );

            let zoom_id =
                self.tree
                    .create_instance("ModuleScript", "ZoomController", Some(cam_mod_id));
            self.set_property(
                zoom_id,
                "Source",
                PropertyValue::String(ZOOM_CONTROLLER_SOURCE.to_string()),
            );
        }
    }

    #[allow(non_snake_case)]
    fn import_parsed_Hierarchy_into(
        &mut self,
        parsed: &derblx_parser::ParsedInstance,
        parent_id: InstanceId,
    ) -> InstanceId {
        let mut referent_map = std::collections::HashMap::new();
        let mut pending_refs = Vec::new();
        self.import_parsed_item(parsed, parent_id, &mut referent_map, &mut pending_refs)
    }

    /// Clones `StarterPlayerScripts` into `Player.PlayerScripts` and `StarterCharacterScripts`
    /// into `Player.Character`, and wires `HumanoidControllerState` to the LocalPlayer's R15 Character.
    pub fn bind_player_and_character_scripts(&mut self, player_id: InstanceId, character_id: InstanceId) {
        self.populate_default_player_scripts();

        // Ensure PlayerScripts container exists under Player and has StarterPlayerScripts cloned
        let ps_id = match self.tree.find_first_child(player_id, "PlayerScripts", false) {
            Some(existing) => existing,
            None => self
                .tree
                .create_instance("PlayerScripts", "PlayerScripts", Some(player_id)),
        };

        let sps_children = self.tree.get_children(self.starter_player_scripts.instance_id);
        for child_id in sps_children {
            let child_name = self
                .tree
                .get(child_id)
                .map(|i| i.name.clone())
                .unwrap_or_default();
            if self.tree.find_first_child(ps_id, &child_name, false).is_none() {
                if let Some(cloned) = self.tree.clone_instance(child_id) {
                    self.tree.set_parent(cloned, Some(ps_id));
                }
            }
        }

        // Clone StarterCharacterScripts (Animate + Health) into Character
        let scs_children = self
            .tree
            .get_children(self.starter_character_scripts.instance_id);
        for child_id in scs_children {
            let child_name = self
                .tree
                .get(child_id)
                .map(|i| i.name.clone())
                .unwrap_or_default();
            if self
                .tree
                .find_first_child(character_id, &child_name, false)
                .is_none()
            {
                if let Some(cloned) = self.tree.clone_instance(child_id) {
                    self.tree.set_parent(cloned, Some(character_id));
                }
            }
        }

        let humanoid_id = self.tree.find_first_child(character_id, "Humanoid", false);
        let hrp_id = self
            .tree
            .find_first_child(character_id, "HumanoidRootPart", false);
        let start_pos = hrp_id
            .and_then(|id| self.tree.get(id))
            .and_then(|i| i.get_property("Position"))
            .and_then(|v| v.as_vector3())
            .unwrap_or(Vector3::new(0.0, 5.0, 14.0));

        self.humanoid_controller.character_id = Some(character_id);
        self.humanoid_controller.humanoid_id = humanoid_id;
        self.humanoid_controller.root_part_id = hrp_id;
        self.humanoid_controller.position = start_pos;
        self.humanoid_controller.velocity = Vector3::ZERO;
        self.workspace.sync_from_tree(&self.tree);
    }

    /// Finds the best spawn point in `Workspace` (any `SpawnLocation` part, or above the Baseplate).
    pub fn find_character_spawn_position(&self) -> Vector3 {
        let descendants = self.tree.get_descendants(self.workspace.instance_id);
        for id in descendants {
            let Some(inst) = self.tree.get(id) else {
                continue;
            };
            if inst.class_name == "SpawnLocation" || inst.name.eq_ignore_ascii_case("SpawnLocation")
            {
                if let Some(pos) = inst.get_property("Position").and_then(|v| v.as_vector3()) {
                    let size_y = inst
                        .get_property("Size")
                        .and_then(|v| v.as_vector3())
                        .map(|s| s.y)
                        .unwrap_or(1.0);
                    return Vector3::new(pos.x, pos.y + size_y * 0.5 + 3.0, pos.z);
                }
            }
        }
        Vector3::new(0.0, 4.0, 14.0)
    }

    /// Steps the 60 Hz Humanoid Controller & R15 `Animate` Procedural Limb Animator.
    pub fn step_humanoid_controller(&mut self, dt: f64) {
        let dt_f = (dt as f32).clamp(1.0 / 240.0, 0.1);
        let Some(char_id) = self.humanoid_controller.character_id else {
            return;
        };
        if !self.tree.contains(char_id) {
            return;
        }
        let Some(hum_id) = self.humanoid_controller.humanoid_id else {
            return;
        };
        let Some(hrp_id) = self.humanoid_controller.root_part_id else {
            return;
        };

        // 1. Sync Humanoid properties from InstanceTree (WalkSpeed, JumpPower, JumpHeight, Health, Jump)
        let mut jump_prop = false;
        let mut health = 100.0f32;
        let mut max_health = 100.0f32;
        if let Some(hum_inst) = self.tree.get(hum_id) {
            if let Some(ws) = hum_inst.get_property("WalkSpeed").and_then(|v| v.as_f32()) {
                self.humanoid_controller.walk_speed = ws.max(0.0);
            }
            if let Some(jp) = hum_inst.get_property("JumpPower").and_then(|v| v.as_f32()) {
                self.humanoid_controller.jump_power = jp.max(0.0);
            }
            if let Some(jh) = hum_inst.get_property("JumpHeight").and_then(|v| v.as_f32()) {
                self.humanoid_controller.jump_height = jh.max(0.0);
            }
            if let Some(ujp) = hum_inst
                .get_property("UseJumpPower")
                .and_then(|v| v.as_bool())
            {
                self.humanoid_controller.use_jump_power = ujp;
            }
            if let Some(hh) = hum_inst.get_property("HipHeight").and_then(|v| v.as_f32()) {
                self.humanoid_controller.hip_height = hh.max(0.5);
            }
            if let Some(ar) = hum_inst
                .get_property("AutoRotate")
                .and_then(|v| v.as_bool())
            {
                self.humanoid_controller.auto_rotate = ar;
            }
            if let Some(j) = hum_inst.get_property("Jump").and_then(|v| v.as_bool()) {
                jump_prop = j;
            }
            if let Some(h) = hum_inst.get_property("Health").and_then(|v| v.as_f32()) {
                health = h;
            }
            if let Some(mh) = hum_inst.get_property("MaxHealth").and_then(|v| v.as_f32()) {
                max_health = mh.max(1.0);
            }
        }

        // Health regeneration (1% MaxHealth/sec matching StarterCharacterScripts/Health)
        if health > 0.0 && health < max_health {
            health = (health + dt_f * 0.01 * max_health).min(max_health);
            if let Some(hum_inst) = self.tree.get_mut(hum_id) {
                hum_inst.set_property("Health", PropertyValue::Float(health as f64));
            }
        }

        // 2. Read Keyboard input from UserInputService (WASD / Arrow keys / Space)
        let mut input_x = 0.0f32;
        let mut input_z = 0.0f32;
        if self.humanoid_controller.camera_follow_enabled {
            if self.user_input_service.is_key_down(KeyCode::W)
                || self.user_input_service.is_key_down(KeyCode::Up)
            {
                input_z -= 1.0;
            }
            if self.user_input_service.is_key_down(KeyCode::S)
                || self.user_input_service.is_key_down(KeyCode::Down)
            {
                input_z += 1.0;
            }
            if self.user_input_service.is_key_down(KeyCode::A)
                || self.user_input_service.is_key_down(KeyCode::Left)
            {
                input_x -= 1.0;
            }
            if self.user_input_service.is_key_down(KeyCode::D)
                || self.user_input_service.is_key_down(KeyCode::Right)
            {
                input_x += 1.0;
            }
        }

        let cam_cf = self
            .workspace
            .current_camera
            .and_then(|cid| self.tree.get(cid))
            .and_then(|c| c.get_property("CFrame"))
            .and_then(|v| v.as_cframe())
            .unwrap_or_else(|| CFrame::from_position(Vector3::new(0.0, 12.0, 26.0)));

        let cam_look = cam_cf.look_vector();
        let cam_right = cam_cf.right_vector();
        let flat_forward = Vector3::new(cam_look.x, 0.0, cam_look.z).unit();
        let flat_right = Vector3::new(cam_right.x, 0.0, cam_right.z).unit();

        let mut world_move_dir = if input_x.abs() > 0.01 || input_z.abs() > 0.01 {
            self.humanoid_controller.move_to_target = None;
            (flat_right * input_x - flat_forward * input_z).unit()
        } else if self.humanoid_controller.scripted_move_dir.magnitude_squared() > 1e-4 {
            let raw = self.humanoid_controller.scripted_move_dir;
            if self.humanoid_controller.scripted_move_camera_relative {
                (flat_right * raw.x - flat_forward * raw.z).unit()
            } else {
                Vector3::new(raw.x, 0.0, raw.z).unit()
            }
        } else if let Some(target) = self.humanoid_controller.move_to_target {
            let delta = Vector3::new(
                target.x - self.humanoid_controller.position.x,
                0.0,
                target.z - self.humanoid_controller.position.z,
            );
            if delta.magnitude() > 0.5 {
                delta.unit()
            } else {
                self.humanoid_controller.move_to_target = None;
                Vector3::ZERO
            }
        } else {
            Vector3::ZERO
        };

        if world_move_dir.magnitude_squared() > 1.0 {
            world_move_dir = world_move_dir.unit();
        }

        // 3. Apply WalkSpeed & AutoRotate
        let walk_speed = self.humanoid_controller.walk_speed;
        self.humanoid_controller.velocity.x = world_move_dir.x * walk_speed;
        self.humanoid_controller.velocity.z = world_move_dir.z * walk_speed;

        if self.humanoid_controller.auto_rotate && world_move_dir.magnitude_squared() > 1e-3 {
            let target_yaw = (-world_move_dir.x).atan2(-world_move_dir.z);
            let mut diff = target_yaw - self.humanoid_controller.yaw;
            while diff > std::f32::consts::PI {
                diff -= 2.0 * std::f32::consts::PI;
            }
            while diff < -std::f32::consts::PI {
                diff += 2.0 * std::f32::consts::PI;
            }
            self.humanoid_controller.yaw += diff * (14.0 * dt_f).min(1.0);
        }

        // 4. Jump & Vertical Gravity
        let wants_jump = jump_prop
            || (self.humanoid_controller.camera_follow_enabled
                && self.user_input_service.is_key_down(KeyCode::Space));
        let gravity = self.workspace.gravity.max(0.0);

        if wants_jump && self.humanoid_controller.grounded {
            let launch_v = if self.humanoid_controller.use_jump_power {
                self.humanoid_controller.jump_power
            } else {
                (2.0 * gravity * self.humanoid_controller.jump_height).sqrt()
            };
            self.humanoid_controller.velocity.y = launch_v;
            self.humanoid_controller.grounded = false;
            self.humanoid_controller.current_state = "Jumping".to_string();
            self.humanoid_controller.active_pose = "Jumping".to_string();
            self.humanoid_controller.active_animation_id =
                "http://www.roblox.com/asset/?id=507765000".to_string();
            if let Some(hum_inst) = self.tree.get_mut(hum_id) {
                hum_inst.set_property("Jump", PropertyValue::Bool(false));
            }
        }

        self.humanoid_controller.velocity.y -= gravity * dt_f;

        // 5. Integrate Position & Resolve Floor Collision against non-character Workspace parts
        let next_x = self.humanoid_controller.position.x + self.humanoid_controller.velocity.x * dt_f;
        let next_z = self.humanoid_controller.position.z + self.humanoid_controller.velocity.z * dt_f;
        let mut next_y =
            self.humanoid_controller.position.y + self.humanoid_controller.velocity.y * dt_f;

        let standing_offset = 1.0 + self.humanoid_controller.hip_height; // half HRP (1.0) + HipHeight (2.0) = 3.0 studs
        let mut highest_floor_y: Option<f32> = None;

        for (part_id, part) in &self.workspace.parts {
            if !part.can_collide || self.tree.is_descendant_of(*part_id, char_id) {
                continue;
            }
            let half = part.size * 0.5;
            let p_min_x = part.cframe.position.x - half.x - 0.65;
            let p_max_x = part.cframe.position.x + half.x + 0.65;
            let p_min_z = part.cframe.position.z - half.z - 0.65;
            let p_max_z = part.cframe.position.z + half.z + 0.65;

            if next_x >= p_min_x && next_x <= p_max_x && next_z >= p_min_z && next_z <= p_max_z {
                let top_y = part.cframe.position.y + half.y;
                let feet_y = self.humanoid_controller.position.y - standing_offset;
                if top_y <= feet_y + 2.25 {
                    highest_floor_y = Some(match highest_floor_y {
                        Some(prev) => prev.max(top_y),
                        None => top_y,
                    });
                }
            }
        }

        if let Some(floor_y) = highest_floor_y {
            let target_root_y = floor_y + standing_offset;
            if next_y <= target_root_y && self.humanoid_controller.velocity.y <= 0.0 {
                next_y = target_root_y;
                self.humanoid_controller.velocity.y = 0.0;
                self.humanoid_controller.grounded = true;
            } else {
                self.humanoid_controller.grounded = false;
            }
        } else {
            self.humanoid_controller.grounded = false;
        }

        // Respawn if fallen below FallenPartsDestroyHeight
        if next_y < self.workspace.fallen_parts_destroy_height {
            let respawn = self.find_character_spawn_position();
            self.humanoid_controller.position = respawn;
            self.humanoid_controller.velocity = Vector3::ZERO;
            self.humanoid_controller.grounded = true;
        } else {
            self.humanoid_controller.position = Vector3::new(next_x, next_y, next_z);
        }

        // 6. Update Humanoid State & Animate Pose (matching playermodules.xml Animate LocalScript)
        let horiz_speed = (self.humanoid_controller.velocity.x
            * self.humanoid_controller.velocity.x
            + self.humanoid_controller.velocity.z * self.humanoid_controller.velocity.z)
            .sqrt();

        if !self.humanoid_controller.grounded {
            if self.humanoid_controller.velocity.y > 1.0 {
                self.humanoid_controller.current_state = "Jumping".to_string();
                self.humanoid_controller.active_pose = "Jumping".to_string();
                self.humanoid_controller.active_animation_id =
                    "http://www.roblox.com/asset/?id=507765000".to_string();
            } else {
                self.humanoid_controller.current_state = "Freefall".to_string();
                self.humanoid_controller.active_pose = "FreeFall".to_string();
                self.humanoid_controller.active_animation_id =
                    "http://www.roblox.com/asset/?id=507767968".to_string();
            }
        } else if horiz_speed > 0.75 {
            self.humanoid_controller.current_state = "Running".to_string();
            self.humanoid_controller.active_pose = "Running".to_string();
            self.humanoid_controller.active_animation_id = if horiz_speed > 10.0 {
                "http://www.roblox.com/asset/?id=913376220".to_string()
            } else {
                "http://www.roblox.com/asset/?id=913402848".to_string()
            };
        } else {
            self.humanoid_controller.current_state = "Running".to_string();
            self.humanoid_controller.active_pose = "Standing".to_string();
            self.humanoid_controller.active_animation_id =
                "http://www.roblox.com/asset/?id=507766388".to_string();
        }

        self.humanoid_controller.anim_time += dt_f;

        if let Some(hum_inst) = self.tree.get_mut(hum_id) {
            hum_inst.set_property(
                "MoveDirection",
                PropertyValue::Vector3(world_move_dir),
            );
            hum_inst.set_property(
                "State",
                PropertyValue::String(self.humanoid_controller.current_state.clone()),
            );
            hum_inst.set_property(
                "Pose",
                PropertyValue::String(self.humanoid_controller.active_pose.clone()),
            );
            hum_inst.set_property(
                "ActiveAnimationId",
                PropertyValue::String(self.humanoid_controller.active_animation_id.clone()),
            );
        }

        // 7. Procedurally animate all 15 R15 limbs and sync to InstanceTree & Workspace.parts
        self.apply_r15_procedural_animation(char_id, hrp_id, horiz_speed);
    }

    fn apply_r15_procedural_animation(
        &mut self,
        char_id: InstanceId,
        hrp_id: InstanceId,
        horiz_speed: f32,
    ) {
        let root_pos = self.humanoid_controller.position;
        let yaw = self.humanoid_controller.yaw;
        let t = self.humanoid_controller.anim_time;
        let pose = self.humanoid_controller.active_pose.as_str();

        let (arm_swing, leg_swing, torso_bob) = match pose {
            "Running" => {
                let speed_scale = (horiz_speed / 16.0).clamp(0.3, 1.5);
                let phase = t * 9.5 * speed_scale;
                (
                    phase.sin() * 0.78 * speed_scale,
                    phase.sin() * 0.68 * speed_scale,
                    (phase * 2.0).cos().abs() * 0.14 * speed_scale,
                )
            }
            "Jumping" => (2.55, -0.25, 0.12),
            "FreeFall" => (2.25, 0.35 * (t * 6.0).sin(), 0.0),
            _ => {
                // Standing / Idle breathing
                let breath = (t * 2.4).sin() * 0.04;
                (breath, 0.0, breath * 0.8)
            }
        };

        let root_cf = cframe_from_yaw_pitch(root_pos, yaw, 0.0);
        self.update_character_part_transform(hrp_id, root_cf, self.humanoid_controller.velocity);

        let transform_offset = |local: Vector3| -> Vector3 {
            let cy = yaw.cos();
            let sy = yaw.sin();
            Vector3::new(
                root_pos.x + local.x * cy + local.z * sy,
                root_pos.y + local.y + torso_bob,
                root_pos.z - local.x * sy + local.z * cy,
            )
        };

        let children = self.tree.get_children(char_id);
        for part_id in children {
            if part_id == hrp_id {
                continue;
            }
            let Some(name) = self.tree.get(part_id).map(|i| i.name.clone()) else {
                continue;
            };
            let (local_offset, limb_pitch) = match name.as_str() {
                "LowerTorso" => (Vector3::new(0.0, -0.75, 0.0), 0.0),
                "UpperTorso" => (Vector3::new(0.0, 0.25, 0.0), 0.0),
                "Head" => (Vector3::new(0.0, 1.65, 0.0), 0.0),
                "LeftUpperArm" => (
                    Vector3::new(-1.45, 0.5, -arm_swing.sin() * 0.25),
                    arm_swing,
                ),
                "LeftLowerArm" => (
                    Vector3::new(-1.45, -0.35, -arm_swing.sin() * 0.55),
                    arm_swing,
                ),
                "LeftHand" => (
                    Vector3::new(-1.45, -0.9, -arm_swing.sin() * 0.78),
                    arm_swing,
                ),
                "RightUpperArm" => (
                    Vector3::new(
                        1.45,
                        0.5,
                        if pose == "Jumping" || pose == "FreeFall" {
                            -arm_swing.sin() * 0.25
                        } else {
                            arm_swing.sin() * 0.25
                        },
                    ),
                    if pose == "Jumping" || pose == "FreeFall" {
                        arm_swing
                    } else {
                        -arm_swing
                    },
                ),
                "RightLowerArm" => (
                    Vector3::new(
                        1.45,
                        -0.35,
                        if pose == "Jumping" || pose == "FreeFall" {
                            -arm_swing.sin() * 0.55
                        } else {
                            arm_swing.sin() * 0.55
                        },
                    ),
                    if pose == "Jumping" || pose == "FreeFall" {
                        arm_swing
                    } else {
                        -arm_swing
                    },
                ),
                "RightHand" => (
                    Vector3::new(
                        1.45,
                        -0.9,
                        if pose == "Jumping" || pose == "FreeFall" {
                            -arm_swing.sin() * 0.78
                        } else {
                            arm_swing.sin() * 0.78
                        },
                    ),
                    if pose == "Jumping" || pose == "FreeFall" {
                        arm_swing
                    } else {
                        -arm_swing
                    },
                ),
                "LeftUpperLeg" => (
                    Vector3::new(-0.5, -1.45, leg_swing.sin() * 0.25),
                    -leg_swing,
                ),
                "LeftLowerLeg" => (
                    Vector3::new(-0.5, -2.3, leg_swing.sin() * 0.55),
                    -leg_swing,
                ),
                "LeftFoot" => (
                    Vector3::new(-0.5, -2.85, leg_swing.sin() * 0.75),
                    -leg_swing,
                ),
                "RightUpperLeg" => (
                    Vector3::new(0.5, -1.45, -leg_swing.sin() * 0.25),
                    leg_swing,
                ),
                "RightLowerLeg" => (
                    Vector3::new(0.5, -2.3, -leg_swing.sin() * 0.55),
                    leg_swing,
                ),
                "RightFoot" => (
                    Vector3::new(0.5, -2.85, -leg_swing.sin() * 0.75),
                    leg_swing,
                ),
                _ => continue,
            };

            let world_pos = transform_offset(local_offset);
            let cf = cframe_from_yaw_pitch(world_pos, yaw, limb_pitch);
            self.update_character_part_transform(part_id, cf, self.humanoid_controller.velocity);
        }
    }

    fn update_character_part_transform(&mut self, part_id: InstanceId, cf: CFrame, vel: Vector3) {
        if let Some(inst) = self.tree.get_mut(part_id) {
            inst.set_property("Position", PropertyValue::Vector3(cf.position));
            inst.set_property("CFrame", PropertyValue::CFrame(cf));
            inst.set_property("Velocity", PropertyValue::Vector3(vel));
            inst.set_property("AssemblyLinearVelocity", PropertyValue::Vector3(vel));
        }
        if let Some(sim_part) = self.workspace.parts.get_mut(&part_id) {
            sim_part.cframe = cf;
            sim_part.velocity = vel;
        }
    }
}

fn cframe_from_yaw_pitch(pos: Vector3, yaw: f32, pitch: f32) -> CFrame {
    let cy = yaw.cos();
    let sy = yaw.sin();
    let cp = pitch.cos();
    let sp = pitch.sin();

    let right = Vector3::new(cy, 0.0, -sy);
    let up = Vector3::new(sy * sp, cp, cy * sp);
    let back = Vector3::new(sy * cp, -sp, cy * cp);

    CFrame {
        position: pos,
        rotation: [
            right.x, up.x, back.x, right.y, up.y, back.y, right.z, up.z, back.z,
        ],
    }
}

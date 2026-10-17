use crate::{
    ApiCatalog, ClassDescriptor, EnumDescriptor, EnumItemDescriptor, EventDescriptor,
    FunctionDescriptor, MemberDescriptor, ParameterDescriptor, PropertyDescriptor,
    SecurityCapabilities, SerializationInfo, TypeDescriptor,
};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct ValidationReport {
    pub is_valid: bool,
    pub total_classes: usize,
    pub total_services: usize,
    pub total_enums: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct CatalogImporter;

impl CatalogImporter {
    pub fn from_json_str(json: &str) -> Result<ApiCatalog, String> {
        serde_json::from_str::<ApiCatalog>(json).map_err(|e| format!("Failed to parse catalog JSON: {e}"))
    }

    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<ApiCatalog, String> {
        let content = fs::read_to_string(path.as_ref())
            .map_err(|e| format!("Failed to read catalog file {:?}: {e}", path.as_ref()))?;
        Self::from_json_str(&content)
    }

    pub fn validate(catalog: &ApiCatalog) -> ValidationReport {
        let mut errors = Vec::new();
        let mut warnings = Vec::new();
        let mut seen_classes = HashSet::new();

        for class in &catalog.classes {
            if class.name.is_empty() {
                errors.push("Found class descriptor with empty Name".to_string());
            }
            if !seen_classes.insert(class.name.as_str()) {
                errors.push(format!("Duplicate class descriptor: {}", class.name));
            }
        }

        for class in &catalog.classes {
            if class.name != "Instance"
                && !class.superclass.is_empty()
                && class.superclass != "<<<ROOT>>>"
                && !seen_classes.contains(class.superclass.as_str())
            {
                warnings.push(format!(
                    "Class '{}' references unknown superclass '{}'",
                    class.name, class.superclass
                ));
            }
        }

        let total_services = catalog.service_classes().len();
        ValidationReport {
            is_valid: errors.is_empty(),
            total_classes: catalog.classes.len(),
            total_services,
            total_enums: catalog.enums.len(),
            errors,
            warnings,
        }
    }
}

fn prop(name: &str, category: &str, type_name: &str) -> MemberDescriptor {
    MemberDescriptor::Property(PropertyDescriptor {
        name: name.to_string(),
        category: category.to_string(),
        value_type: TypeDescriptor::primitive(type_name),
        serialization: SerializationInfo {
            can_load: true,
            can_save: true,
        },
        security: SecurityCapabilities::default(),
        thread_safety: "ReadSafe".to_string(),
        tags: Vec::new(),
    })
}

fn func(name: &str, params: &[(&str, &str)], ret: &str) -> MemberDescriptor {
    MemberDescriptor::Function(FunctionDescriptor {
        name: name.to_string(),
        parameters: params
            .iter()
            .map(|(n, t)| ParameterDescriptor {
                name: (*n).to_string(),
                param_type: TypeDescriptor::primitive(t),
                default_value: None,
            })
            .collect(),
        return_type: TypeDescriptor::primitive(ret),
        security: "None".to_string(),
        thread_safety: "Safe".to_string(),
        tags: Vec::new(),
    })
}

fn event(name: &str, params: &[(&str, &str)]) -> MemberDescriptor {
    MemberDescriptor::Event(EventDescriptor {
        name: name.to_string(),
        parameters: params
            .iter()
            .map(|(n, t)| ParameterDescriptor {
                name: (*n).to_string(),
                param_type: TypeDescriptor::primitive(t),
                default_value: None,
            })
            .collect(),
        security: "None".to_string(),
        thread_safety: "Safe".to_string(),
        tags: Vec::new(),
    })
}

fn service_class(name: &str, superclass: &str, members: Vec<MemberDescriptor>) -> ClassDescriptor {
    ClassDescriptor {
        name: name.to_string(),
        superclass: superclass.to_string(),
        memory_category: "Instances".to_string(),
        members,
        tags: vec!["NotCreatable".to_string(), "Service".to_string()],
    }
}

fn creatable_class(name: &str, superclass: &str, members: Vec<MemberDescriptor>) -> ClassDescriptor {
    ClassDescriptor {
        name: name.to_string(),
        superclass: superclass.to_string(),
        memory_category: "Instances".to_string(),
        members,
        tags: Vec::new(),
    }
}

pub fn build_default_catalog() -> ApiCatalog {
    let classes = vec![
        ClassDescriptor {
            name: "Instance".to_string(),
            superclass: "<<<ROOT>>>".to_string(),
            memory_category: "Instances".to_string(),
            members: vec![
                prop("Name", "Data", "string"),
                prop("ClassName", "Data", "string"),
                prop("Archivable", "Data", "bool"),
                func("Destroy", &[], "void"),
                func("Clone", &[], "Instance"),
                func("FindFirstChild", &[("name", "string"), ("recursive", "bool")], "Instance"),
                func("GetChildren", &[], "Objects"),
                func("GetDescendants", &[], "Objects"),
                func("IsA", &[("className", "string")], "bool"),
                event("ChildAdded", &[("child", "Instance")]),
                event("ChildRemoved", &[("child", "Instance")]),
                event("Changed", &[("property", "string")]),
                event("Destroying", &[]),
            ],
            tags: vec!["NotCreatable".to_string()],
        },
        creatable_class("ServiceProvider", "Instance", vec![
            func("GetService", &[("className", "string")], "Instance"),
            func("FindService", &[("className", "string")], "Instance"),
            event("ServiceAdded", &[("service", "Instance")]),
            event("ServiceRemoving", &[("service", "Instance")]),
        ]),
        service_class("DataModel", "ServiceProvider", vec![
            prop("PlaceId", "Data", "int64"),
            prop("GameId", "Data", "int64"),
            prop("JobId", "Data", "string"),
            prop("CreatorId", "Data", "int64"),
            prop("PlaceVersion", "Data", "int"),
            func("IsLoaded", &[], "bool"),
            func("BindToClose", &[("function", "Function")], "void"),
            event("Loaded", &[]),
        ]),
        creatable_class("PVInstance", "Instance", vec![
            func("GetPivot", &[], "CFrame"),
            func("PivotTo", &[("targetCFrame", "CFrame")], "void"),
        ]),
        creatable_class("Model", "PVInstance", vec![
            prop("PrimaryPart", "Data", "BasePart"),
            func("MoveTo", &[("position", "Vector3")], "void"),
            func("GetBoundingBox", &[], "Tuple"),
        ]),
        creatable_class("BasePart", "PVInstance", vec![
            prop("Anchored", "Part", "bool"),
            prop("CanCollide", "Part", "bool"),
            prop("CanTouch", "Part", "bool"),
            prop("CanQuery", "Part", "bool"),
            prop("Transparency", "Appearance", "float"),
            prop("Color", "Appearance", "Color3"),
            prop("Position", "Data", "Vector3"),
            prop("Size", "Part", "Vector3"),
            prop("CFrame", "Data", "CFrame"),
            prop("Velocity", "Data", "Vector3"),
            prop("Massless", "Part", "bool"),
            prop("CollisionGroup", "Part", "string"),
            event("Touched", &[("otherPart", "BasePart")]),
            event("TouchEnded", &[("otherPart", "BasePart")]),
        ]),
        creatable_class("Part", "BasePart", vec![
            prop("Shape", "Part", "PartType"),
        ]),
        creatable_class("MeshPart", "BasePart", vec![
            prop("MeshId", "Data", "string"),
            prop("TextureID", "Data", "string"),
        ]),
        creatable_class("SpawnLocation", "Part", vec![
            prop("Neutral", "Teams", "bool"),
            prop("TeamColor", "Teams", "BrickColor"),
            prop("Duration", "Forcefield", "int"),
        ]),
        creatable_class("Folder", "Instance", vec![]),
        creatable_class("Configuration", "Instance", vec![]),
        creatable_class("Camera", "Instance", vec![
            prop("CFrame", "Data", "CFrame"),
            prop("Focus", "Data", "CFrame"),
            prop("FieldOfView", "Data", "float"),
            prop("ViewportSize", "Data", "Vector2"),
        ]),
        creatable_class("Humanoid", "Instance", vec![
            prop("Health", "Game", "float"),
            prop("MaxHealth", "Game", "float"),
            prop("WalkSpeed", "Game", "float"),
            prop("JumpPower", "Jump Settings", "float"),
            prop("JumpHeight", "Jump Settings", "float"),
            prop("HipHeight", "Game", "float"),
            func("TakeDamage", &[("amount", "float")], "void"),
            func("MoveTo", &[("location", "Vector3")], "void"),
            event("Died", &[]),
            event("HealthChanged", &[("health", "float")]),
        ]),
        creatable_class("LuaSourceContainer", "Instance", vec![]),
        creatable_class("BaseScript", "LuaSourceContainer", vec![
            prop("Disabled", "Behavior", "bool"),
            prop("Enabled", "Behavior", "bool"),
        ]),
        creatable_class("Script", "BaseScript", vec![
            prop("Source", "Data", "ProtectedString"),
        ]),
        creatable_class("LocalScript", "Script", vec![]),
        creatable_class("ModuleScript", "LuaSourceContainer", vec![
            prop("Source", "Data", "ProtectedString"),
        ]),
        creatable_class("RemoteEvent", "Instance", vec![
            func("FireServer", &[], "void"),
            func("FireClient", &[("player", "Player")], "void"),
            func("FireAllClients", &[], "void"),
            event("OnServerEvent", &[("player", "Player")]),
            event("OnClientEvent", &[]),
        ]),
        creatable_class("RemoteFunction", "Instance", vec![
            func("InvokeServer", &[], "Variant"),
            func("InvokeClient", &[("player", "Player")], "Variant"),
        ]),
        creatable_class("BindableEvent", "Instance", vec![
            func("Fire", &[], "void"),
            event("Event", &[]),
        ]),
        creatable_class("BindableFunction", "Instance", vec![
            func("Invoke", &[], "Variant"),
        ]),
        creatable_class("Sound", "Instance", vec![
            prop("SoundId", "Data", "string"),
            prop("Volume", "State", "float"),
            prop("PlaybackSpeed", "State", "float"),
            prop("Looped", "State", "bool"),
            prop("Playing", "State", "bool"),
            func("Play", &[], "void"),
            func("Stop", &[], "void"),
            func("Pause", &[], "void"),
            event("Ended", &[("soundId", "string")]),
        ]),
        creatable_class("Tool", "Model", vec![
            prop("Enabled", "State", "bool"),
            prop("RequiresHandle", "State", "bool"),
            prop("CanBeDropped", "State", "bool"),
            prop("ToolTip", "State", "string"),
            func("Activate", &[], "void"),
            event("Activated", &[]),
            event("Equipped", &[]),
            event("Unequipped", &[]),
        ]),
        creatable_class("ProximityPrompt", "Instance", vec![
            prop("ActionText", "Data", "string"),
            prop("ObjectText", "Data", "string"),
            prop("HoldDuration", "Data", "float"),
            prop("MaxActivationDistance", "Data", "float"),
            prop("Enabled", "Data", "bool"),
            event("Triggered", &[("playerWhoTriggered", "Player")]),
        ]),
        creatable_class("Team", "Instance", vec![
            prop("TeamColor", "Data", "BrickColor"),
            prop("AutoAssignable", "Data", "bool"),
            func("GetPlayers", &[], "Objects"),
            event("PlayerAdded", &[("player", "Player")]),
            event("PlayerRemoved", &[("player", "Player")]),
        ]),
        creatable_class("ValueBase", "Instance", vec![]),
        creatable_class("IntValue", "ValueBase", vec![prop("Value", "Data", "int64")]),
        creatable_class("NumberValue", "ValueBase", vec![prop("Value", "Data", "double")]),
        creatable_class("StringValue", "ValueBase", vec![prop("Value", "Data", "string")]),
        creatable_class("BoolValue", "ValueBase", vec![prop("Value", "Data", "bool")]),
        creatable_class("ObjectValue", "ValueBase", vec![prop("Value", "Data", "Instance")]),
        creatable_class("Vector3Value", "ValueBase", vec![prop("Value", "Data", "Vector3")]),
        creatable_class("Color3Value", "ValueBase", vec![prop("Value", "Data", "Color3")]),
        // === UI Hierarchy Classes ===
        creatable_class("GuiBase", "Instance", vec![]),
        creatable_class("GuiBase2d", "GuiBase", vec![
            prop("AbsolutePosition", "Data", "Vector2"),
            prop("AbsoluteSize", "Data", "Vector2"),
            prop("AbsoluteRotation", "Data", "float"),
        ]),
        creatable_class("LayerCollector", "GuiBase2d", vec![
            prop("Enabled", "Data", "bool"),
            prop("ResetOnSpawn", "Data", "bool"),
            prop("ZIndexBehavior", "Data", "ZIndexBehavior"),
        ]),
        creatable_class("ScreenGui", "LayerCollector", vec![
            prop("DisplayOrder", "Data", "int"),
            prop("IgnoreGuiInset", "Data", "bool"),
        ]),
        creatable_class("BillboardGui", "LayerCollector", vec![
            prop("Adornee", "Data", "Instance"),
            prop("Size", "Data", "UDim2"),
            prop("StudsOffset", "Data", "Vector3"),
            prop("AlwaysOnTop", "Data", "bool"),
            prop("MaxDistance", "Data", "float"),
        ]),
        creatable_class("SurfaceGui", "LayerCollector", vec![
            prop("Adornee", "Data", "Instance"),
            prop("Face", "Data", "NormalId"),
            prop("CanvasSize", "Data", "Vector2"),
            prop("PixelsPerStud", "Data", "float"),
            prop("AlwaysOnTop", "Data", "bool"),
        ]),
        creatable_class("GuiObject", "GuiBase2d", vec![
            prop("Active", "Data", "bool"),
            prop("AnchorPoint", "Data", "Vector2"),
            prop("AutomaticSize", "Data", "AutomaticSize"),
            prop("BackgroundColor3", "Data", "Color3"),
            prop("BackgroundTransparency", "Data", "float"),
            prop("BorderColor3", "Data", "Color3"),
            prop("BorderSizePixel", "Data", "int"),
            prop("ClipsDescendants", "Data", "bool"),
            prop("LayoutOrder", "Data", "int"),
            prop("Position", "Data", "UDim2"),
            prop("Rotation", "Data", "float"),
            prop("Selectable", "Data", "bool"),
            prop("Size", "Data", "UDim2"),
            prop("SizeConstraint", "Data", "SizeConstraint"),
            prop("Visible", "Data", "bool"),
            prop("ZIndex", "Data", "int"),
        ]),
        creatable_class("Frame", "GuiObject", vec![]),
        creatable_class("ScrollingFrame", "GuiObject", vec![
            prop("CanvasPosition", "Scrolling", "Vector2"),
            prop("CanvasSize", "Scrolling", "UDim2"),
            prop("ScrollBarThickness", "Scrolling", "int"),
            prop("ScrollingEnabled", "Scrolling", "bool"),
        ]),
        creatable_class("CanvasGroup", "GuiObject", vec![
            prop("GroupColor3", "Appearance", "Color3"),
            prop("GroupTransparency", "Appearance", "float"),
        ]),
        creatable_class("ViewportFrame", "GuiObject", vec![
            prop("Ambient", "Appearance", "Color3"),
            prop("LightColor", "Appearance", "Color3"),
            prop("LightDirection", "Appearance", "Vector3"),
            prop("CurrentCamera", "Data", "Camera"),
        ]),
        creatable_class("GuiLabel", "GuiObject", vec![]),
        creatable_class("TextLabel", "GuiLabel", vec![
            prop("Text", "Text", "string"),
            prop("TextColor3", "Text", "Color3"),
            prop("TextTransparency", "Text", "float"),
            prop("TextSize", "Text", "float"),
            prop("Font", "Text", "Font"),
            prop("TextScaled", "Text", "bool"),
            prop("TextWrapped", "Text", "bool"),
            prop("TextXAlignment", "Text", "TextXAlignment"),
            prop("TextYAlignment", "Text", "TextYAlignment"),
        ]),
        creatable_class("ImageLabel", "GuiLabel", vec![
            prop("Image", "Image", "string"),
            prop("ImageColor3", "Image", "Color3"),
            prop("ImageTransparency", "Image", "float"),
            prop("ScaleType", "Image", "ScaleType"),
        ]),
        creatable_class("GuiButton", "GuiObject", vec![
            prop("AutoButtonColor", "Data", "bool"),
            prop("Modal", "Data", "bool"),
            prop("Selected", "Data", "bool"),
            event("Activated", &[]),
            event("MouseButton1Click", &[]),
            event("MouseButton1Down", &[("x", "int"), ("y", "int")]),
            event("MouseButton1Up", &[("x", "int"), ("y", "int")]),
        ]),
        creatable_class("TextButton", "GuiButton", vec![
            prop("Text", "Text", "string"),
            prop("TextColor3", "Text", "Color3"),
            prop("TextTransparency", "Text", "float"),
            prop("TextSize", "Text", "float"),
            prop("Font", "Text", "Font"),
            prop("TextScaled", "Text", "bool"),
            prop("TextWrapped", "Text", "bool"),
            prop("TextXAlignment", "Text", "TextXAlignment"),
            prop("TextYAlignment", "Text", "TextYAlignment"),
        ]),
        creatable_class("ImageButton", "GuiButton", vec![
            prop("Image", "Image", "string"),
            prop("HoverImage", "Image", "string"),
            prop("PressedImage", "Image", "string"),
            prop("ImageColor3", "Image", "Color3"),
            prop("ImageTransparency", "Image", "float"),
        ]),
        creatable_class("TextBox", "GuiObject", vec![
            prop("Text", "Text", "string"),
            prop("PlaceholderText", "Text", "string"),
            prop("TextColor3", "Text", "Color3"),
            prop("TextSize", "Text", "float"),
            prop("ClearTextOnFocus", "Data", "bool"),
            prop("TextEditable", "Data", "bool"),
            event("Focused", &[]),
            event("FocusLost", &[("enterPressed", "bool")]),
        ]),
        creatable_class("UIBase", "Instance", vec![]),
        creatable_class("UIComponent", "UIBase", vec![]),
        creatable_class("UILayout", "UIComponent", vec![]),
        creatable_class("UIGridStyleLayout", "UILayout", vec![
            prop("FillDirection", "Behaviour", "FillDirection"),
            prop("HorizontalAlignment", "Behaviour", "HorizontalAlignment"),
            prop("VerticalAlignment", "Behaviour", "VerticalAlignment"),
            prop("SortOrder", "Behaviour", "SortOrder"),
            prop("AbsoluteContentSize", "Data", "Vector2"),
        ]),
        creatable_class("UIListLayout", "UIGridStyleLayout", vec![
            prop("Padding", "Behaviour", "UDim"),
        ]),
        creatable_class("UIGridLayout", "UIGridStyleLayout", vec![
            prop("CellPadding", "Behaviour", "UDim2"),
            prop("CellSize", "Behaviour", "UDim2"),
            prop("FillDirectionMaxCells", "Behaviour", "int"),
        ]),
        creatable_class("UIPageLayout", "UIGridStyleLayout", vec![]),
        creatable_class("UIPadding", "UIComponent", vec![
            prop("PaddingTop", "Behaviour", "UDim"),
            prop("PaddingBottom", "Behaviour", "UDim"),
            prop("PaddingLeft", "Behaviour", "UDim"),
            prop("PaddingRight", "Behaviour", "UDim"),
        ]),
        creatable_class("UICorner", "UIComponent", vec![
            prop("CornerRadius", "Appearance", "UDim"),
        ]),
        creatable_class("UIStroke", "UIComponent", vec![
            prop("Color", "Appearance", "Color3"),
            prop("Thickness", "Appearance", "float"),
            prop("Transparency", "Appearance", "float"),
            prop("Enabled", "Appearance", "bool"),
        ]),
        creatable_class("UIGradient", "UIComponent", vec![
            prop("Color", "Appearance", "Color3"),
            prop("Transparency", "Appearance", "float"),
            prop("Rotation", "Appearance", "float"),
            prop("Enabled", "Appearance", "bool"),
        ]),
        creatable_class("UIScale", "UIComponent", vec![
            prop("Scale", "Behaviour", "float"),
        ]),
        creatable_class("UIConstraint", "UIComponent", vec![]),
        creatable_class("UIAspectRatioConstraint", "UIConstraint", vec![
            prop("AspectRatio", "Behaviour", "float"),
            prop("AspectType", "Behaviour", "AspectType"),
            prop("DominantAxis", "Behaviour", "DominantAxis"),
        ]),
        creatable_class("UISizeConstraint", "UIConstraint", vec![
            prop("MinSize", "Behaviour", "Vector2"),
            prop("MaxSize", "Behaviour", "Vector2"),
        ]),
        creatable_class("UITextSizeConstraint", "UIConstraint", vec![
            prop("MinTextSize", "Behaviour", "int"),
            prop("MaxTextSize", "Behaviour", "int"),
        ]),
        // === Services ===
        service_class("Workspace", "Model", vec![
            prop("Gravity", "Data", "float"),
            prop("FallenPartsDestroyHeight", "Data", "float"),
            prop("DistributedGameTime", "Data", "double"),
            prop("StreamingEnabled", "Streaming", "bool"),
            prop("GlobalWind", "Wind", "Vector3"),
            func("Raycast", &[("origin", "Vector3"), ("direction", "Vector3")], "RaycastResult"),
            func("GetServerTimeNow", &[], "double"),
            func("GetRealPhysicsFPS", &[], "double"),
        ]),
        service_class("Players", "Instance", vec![
            prop("MaxPlayers", "Data", "int"),
            prop("CharacterAutoLoads", "Data", "bool"),
            prop("RespawnTime", "Data", "float"),
            func("GetPlayers", &[], "Objects"),
            func("GetPlayerByUserId", &[("userId", "int64")], "Player"),
            event("PlayerAdded", &[("player", "Player")]),
            event("PlayerRemoving", &[("player", "Player")]),
        ]),
        service_class("Lighting", "Instance", vec![
            prop("Ambient", "Appearance", "Color3"),
            prop("Brightness", "Appearance", "float"),
            prop("ClockTime", "Data", "float"),
            prop("TimeOfDay", "Data", "string"),
            prop("GlobalShadows", "Appearance", "bool"),
            prop("OutdoorAmbient", "Appearance", "Color3"),
            prop("FogStart", "Fog", "float"),
            prop("FogEnd", "Fog", "float"),
            prop("FogColor", "Fog", "Color3"),
            func("GetMinutesAfterMidnight", &[], "double"),
            func("SetMinutesAfterMidnight", &[("minutes", "double")], "void"),
            event("LightingChanged", &[("skyboxChanged", "bool")]),
        ]),
        service_class("ReplicatedStorage", "Instance", vec![]),
        service_class("ReplicatedFirst", "Instance", vec![
            func("RemoveDefaultLoadingScreen", &[], "void"),
            func("IsFinishedReplicating", &[], "bool"),
            event("FinishedReplicating", &[]),
        ]),
        service_class("ServerScriptService", "Instance", vec![
            prop("LoadStringEnabled", "Behavior", "bool"),
        ]),
        service_class("ServerStorage", "Instance", vec![]),
        service_class("StarterGui", "Instance", vec![
            prop("ResetPlayerGuiOnSpawn", "Data", "bool"),
            prop("ShowDevelopmentGui", "Data", "bool"),
            func("SetCoreGuiEnabled", &[("coreGuiType", "CoreGuiType"), ("enabled", "bool")], "void"),
            func("GetCoreGuiEnabled", &[("coreGuiType", "CoreGuiType")], "bool"),
        ]),
        service_class("StarterPack", "Instance", vec![]),
        service_class("StarterPlayer", "Instance", vec![
            prop("CharacterWalkSpeed", "Character", "float"),
            prop("CharacterJumpPower", "Character", "float"),
            prop("CharacterJumpHeight", "Character", "float"),
            prop("CameraMaxZoomDistance", "Camera", "float"),
            prop("CameraMinZoomDistance", "Camera", "float"),
            prop("AutoJumpEnabled", "Character", "bool"),
        ]),
        service_class("StarterPlayerScripts", "Instance", vec![]),
        service_class("StarterCharacterScripts", "Instance", vec![]),
        service_class("RunService", "Instance", vec![
            func("IsClient", &[], "bool"),
            func("IsServer", &[], "bool"),
            func("IsStudio", &[], "bool"),
            func("IsRunning", &[], "bool"),
            func("BindToRenderStep", &[("name", "string"), ("priority", "int")], "void"),
            func("UnbindFromRenderStep", &[("name", "string")], "void"),
            event("Heartbeat", &[("deltaTime", "double")]),
            event("RenderStepped", &[("deltaTime", "double")]),
            event("Stepped", &[("time", "double"), ("deltaTime", "double")]),
            event("PreRender", &[("deltaTimeRender", "double")]),
            event("PreAnimation", &[("deltaTime", "double")]),
            event("PreSimulation", &[("deltaTimeSim", "double")]),
            event("PostSimulation", &[("deltaTimeSim", "double")]),
        ]),
        service_class("TweenService", "Instance", vec![
            func("Create", &[("instance", "Instance"), ("tweenInfo", "TweenInfo")], "Tween"),
            func("GetValue", &[("alpha", "float"), ("easingStyle", "EasingStyle"), ("easingDirection", "EasingDirection")], "float"),
        ]),
        service_class("UserInputService", "Instance", vec![
            prop("MouseEnabled", "State", "bool"),
            prop("KeyboardEnabled", "State", "bool"),
            prop("TouchEnabled", "State", "bool"),
            prop("GamepadEnabled", "State", "bool"),
            func("IsKeyDown", &[("keyCode", "KeyCode")], "bool"),
            func("GetMouseLocation", &[], "Vector2"),
            event("InputBegan", &[("input", "InputObject"), ("gameProcessedEvent", "bool")]),
            event("InputChanged", &[("input", "InputObject"), ("gameProcessedEvent", "bool")]),
            event("InputEnded", &[("input", "InputObject"), ("gameProcessedEvent", "bool")]),
        ]),
        service_class("ContextActionService", "Instance", vec![
            func("BindAction", &[("actionName", "string")], "void"),
            func("UnbindAction", &[("actionName", "string")], "void"),
            func("UnbindAllActions", &[], "void"),
        ]),
        service_class("SoundService", "Instance", vec![
            prop("AmbientReverb", "Settings", "ReverbType"),
            prop("DistanceFactor", "Settings", "float"),
            prop("DopplerScale", "Settings", "float"),
            prop("RolloffScale", "Settings", "float"),
            prop("RespectFilteringEnabled", "Settings", "bool"),
            func("PlayLocalSound", &[("sound", "Instance")], "void"),
        ]),
        service_class("PhysicsService", "Instance", vec![
            func("RegisterCollisionGroup", &[("name", "string")], "void"),
            func("UnregisterCollisionGroup", &[("name", "string")], "void"),
            func("IsCollisionGroupRegistered", &[("name", "string")], "bool"),
            func("CollisionGroupSetCollidable", &[("name1", "string"), ("name2", "string"), ("collidable", "bool")], "void"),
            func("CollisionGroupsAreCollidable", &[("name1", "string"), ("name2", "string")], "bool"),
        ]),
        service_class("CollectionService", "Instance", vec![
            func("AddTag", &[("instance", "Instance"), ("tag", "string")], "void"),
            func("RemoveTag", &[("instance", "Instance"), ("tag", "string")], "void"),
            func("HasTag", &[("instance", "Instance"), ("tag", "string")], "bool"),
            func("GetTags", &[("instance", "Instance")], "Array"),
            func("GetTagged", &[("tag", "string")], "Objects"),
            func("GetAllTags", &[], "Array"),
        ]),
        service_class("Debris", "Instance", vec![
            func("AddItem", &[("item", "Instance"), ("lifetime", "double")], "void"),
        ]),
        service_class("DataStoreService", "Instance", vec![
            func("GetDataStore", &[("name", "string"), ("scope", "string")], "GlobalDataStore"),
            func("GetGlobalDataStore", &[], "GlobalDataStore"),
            func("GetOrderedDataStore", &[("name", "string"), ("scope", "string")], "OrderedDataStore"),
        ]),
        service_class("MemoryStoreService", "Instance", vec![
            func("GetSortedMap", &[("name", "string")], "MemoryStoreSortedMap"),
            func("GetQueue", &[("name", "string"), ("invisibilityTimeout", "int")], "MemoryStoreQueue"),
            func("GetHashMap", &[("name", "string")], "MemoryStoreHashMap"),
        ]),
        service_class("HttpService", "Instance", vec![
            prop("HttpEnabled", "Http", "bool"),
            func("GenerateGUID", &[("wrapInCurlyBraces", "bool")], "string"),
            func("JSONEncode", &[("input", "Variant")], "string"),
            func("JSONDecode", &[("input", "string")], "Variant"),
            func("UrlEncode", &[("input", "string")], "string"),
        ]),
        service_class("PathfindingService", "Instance", vec![
            func("CreatePath", &[], "Path"),
            func("FindPathAsync", &[("start", "Vector3"), ("finish", "Vector3")], "Path"),
        ]),
        service_class("Teams", "Instance", vec![
            func("GetTeams", &[], "Objects"),
            func("RebalanceTeams", &[], "void"),
        ]),
        service_class("TextChatService", "Instance", vec![
            prop("CreateDefaultTextChannels", "Data", "bool"),
            prop("CreateDefaultCommands", "Data", "bool"),
            event("MessageReceived", &[("textChatMessage", "TextChatMessage")]),
        ]),
        service_class("Chat", "Instance", vec![
            func("FilterStringAsync", &[("stringToFilter", "string")], "string"),
            func("FilterStringForBroadcast", &[("stringToFilter", "string")], "string"),
        ]),
        service_class("MarketplaceService", "Instance", vec![
            func("UserOwnsGamePassAsync", &[("userId", "int64"), ("gamePassId", "int64")], "bool"),
            func("PlayerOwnsAsset", &[("player", "Player"), ("assetId", "int64")], "bool"),
            func("GetProductInfo", &[("assetId", "int64")], "Dictionary"),
        ]),
        service_class("BadgeService", "Instance", vec![
            func("AwardBadge", &[("userId", "int64"), ("badgeId", "int64")], "bool"),
            func("UserHasBadgeAsync", &[("userId", "int64"), ("badgeId", "int64")], "bool"),
            func("GetBadgeInfoAsync", &[("badgeId", "int64")], "Dictionary"),
        ]),
        service_class("TeleportService", "Instance", vec![
            func("Teleport", &[("placeId", "int64"), ("player", "Player")], "void"),
            func("ReserveServer", &[("placeId", "int64")], "Tuple"),
        ]),
        service_class("ProximityPromptService", "Instance", vec![
            prop("Enabled", "Data", "bool"),
            prop("MaxPromptsVisible", "Data", "int"),
            event("PromptTriggered", &[("prompt", "ProximityPrompt"), ("playerWhoTriggered", "Player")]),
        ]),
        service_class("GuiService", "Instance", vec![
            prop("MenuIsOpen", "State", "bool"),
            prop("AutoSelectGuiEnabled", "State", "bool"),
            prop("GuiNavigationEnabled", "State", "bool"),
            func("GetGuiInset", &[], "Tuple"),
            func("IsTenFootInterface", &[], "bool"),
            event("MenuOpened", &[]),
            event("MenuClosed", &[]),
        ]),
        service_class("MessagingService", "Instance", vec![
            func("PublishAsync", &[("topic", "string"), ("message", "Variant")], "void"),
            func("SubscribeAsync", &[("topic", "string")], "RBXScriptConnection"),
        ]),
        service_class("LogService", "Instance", vec![
            func("GetLogHistory", &[], "Array"),
            func("ClearOutput", &[], "void"),
            event("MessageOut", &[("message", "string"), ("messageType", "MessageType")]),
        ]),
        service_class("LocalizationService", "Instance", vec![
            prop("RobloxLocaleId", "Data", "string"),
            prop("SystemLocaleId", "Data", "string"),
        ]),
        service_class("PolicyService", "Instance", vec![
            func("GetPolicyInfoForPlayerAsync", &[("player", "Player")], "Dictionary"),
        ]),
        service_class("AnalyticsService", "Instance", vec![
            func("LogCustomEvent", &[("player", "Player"), ("eventName", "string")], "void"),
        ]),
        service_class("AssetService", "Instance", vec![
            func("CreatePlaceAsync", &[("placeName", "string"), ("templatePlaceID", "int64")], "int64"),
        ]),
        service_class("InsertService", "Instance", vec![
            func("LoadAsset", &[("assetId", "int64")], "Instance"),
        ]),
        service_class("Selection", "Instance", vec![
            func("Get", &[], "Objects"),
            func("Set", &[("selection", "Objects")], "void"),
            event("SelectionChanged", &[]),
        ]),
        service_class("ChangeHistoryService", "Instance", vec![
            func("SetWaypoint", &[("name", "string")], "void"),
            func("Undo", &[], "void"),
            func("Redo", &[], "void"),
        ]),
    ];

    let enums = vec![
        EnumDescriptor {
            name: "PartType".to_string(),
            items: vec![
                EnumItemDescriptor { name: "Ball".to_string(), value: 0, tags: vec![] },
                EnumItemDescriptor { name: "Block".to_string(), value: 1, tags: vec![] },
                EnumItemDescriptor { name: "Cylinder".to_string(), value: 2, tags: vec![] },
                EnumItemDescriptor { name: "Wedge".to_string(), value: 3, tags: vec![] },
                EnumItemDescriptor { name: "CornerWedge".to_string(), value: 4, tags: vec![] },
            ],
            tags: vec![],
        },
        EnumDescriptor {
            name: "EasingStyle".to_string(),
            items: vec![
                EnumItemDescriptor { name: "Linear".to_string(), value: 0, tags: vec![] },
                EnumItemDescriptor { name: "Sine".to_string(), value: 1, tags: vec![] },
                EnumItemDescriptor { name: "Back".to_string(), value: 2, tags: vec![] },
                EnumItemDescriptor { name: "Quad".to_string(), value: 3, tags: vec![] },
                EnumItemDescriptor { name: "Quart".to_string(), value: 4, tags: vec![] },
                EnumItemDescriptor { name: "Quint".to_string(), value: 5, tags: vec![] },
                EnumItemDescriptor { name: "Bounce".to_string(), value: 6, tags: vec![] },
                EnumItemDescriptor { name: "Elastic".to_string(), value: 7, tags: vec![] },
                EnumItemDescriptor { name: "Exponential".to_string(), value: 8, tags: vec![] },
                EnumItemDescriptor { name: "Circular".to_string(), value: 9, tags: vec![] },
                EnumItemDescriptor { name: "Cubic".to_string(), value: 10, tags: vec![] },
            ],
            tags: vec![],
        },
        EnumDescriptor {
            name: "EasingDirection".to_string(),
            items: vec![
                EnumItemDescriptor { name: "In".to_string(), value: 0, tags: vec![] },
                EnumItemDescriptor { name: "Out".to_string(), value: 1, tags: vec![] },
                EnumItemDescriptor { name: "InOut".to_string(), value: 2, tags: vec![] },
            ],
            tags: vec![],
        },
    ];

    ApiCatalog {
        version: 1,
        classes,
        enums,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_catalog_valid() {
        let catalog = build_default_catalog();
        let report = CatalogImporter::validate(&catalog);
        assert!(report.is_valid, "Errors: {:?}", report.errors);
        assert!(report.total_services >= 30);
        assert!(catalog.is_a("Part", "BasePart"));
        assert!(catalog.is_a("Part", "PVInstance"));
        assert!(catalog.is_a("Part", "Instance"));
        assert!(catalog.is_a("Workspace", "Model"));
        assert!(catalog.is_a("LocalScript", "BaseScript"));
    }
}

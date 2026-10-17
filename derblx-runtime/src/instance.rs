use crate::signal::RBXScriptSignal;
use crate::types::{CFrame, Color3, InstanceId, PartType, PropertyValue, UDim, UDim2, Vector2, Vector3};
use derblx_api_catalog::ApiCatalog;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_INSTANCE_ID: AtomicU64 = AtomicU64::new(1);

pub fn allocate_instance_id() -> InstanceId {
    NEXT_INSTANCE_ID.fetch_add(1, Ordering::SeqCst)
}

#[derive(Debug, Clone)]
pub struct Instance {
    pub id: InstanceId,
    pub class_name: String,
    pub name: String,
    pub parent: Option<InstanceId>,
    pub children: Vec<InstanceId>,
    pub archivable: bool,
    pub properties: HashMap<String, PropertyValue>,
    pub attributes: HashMap<String, PropertyValue>,
    pub child_added: RBXScriptSignal<InstanceId>,
    pub child_removed: RBXScriptSignal<InstanceId>,
    pub changed: RBXScriptSignal<String>,
    pub destroying: RBXScriptSignal<InstanceId>,
}

impl Instance {
    pub fn new(class_name: impl Into<String>, name: impl Into<String>) -> Self {
        let class_name = class_name.into();
        let name = name.into();
        let id = allocate_instance_id();
        let mut properties = HashMap::new();
        seed_default_properties(&class_name, &mut properties);

        Self {
            id,
            class_name: class_name.clone(),
            name,
            parent: None,
            children: Vec::new(),
            archivable: true,
            properties,
            attributes: HashMap::new(),
            child_added: RBXScriptSignal::new("ChildAdded"),
            child_removed: RBXScriptSignal::new("ChildRemoved"),
            changed: RBXScriptSignal::new("Changed"),
            destroying: RBXScriptSignal::new("Destroying"),
        }
    }

    pub fn get_property(&self, key: &str) -> Option<PropertyValue> {
        match key {
            "Name" => Some(PropertyValue::String(self.name.clone())),
            "ClassName" => Some(PropertyValue::String(self.class_name.clone())),
            "Archivable" => Some(PropertyValue::Bool(self.archivable)),
            "Parent" => Some(PropertyValue::InstanceRef(self.parent)),
            _ => self.properties.get(key).cloned(),
        }
    }

    pub fn set_property(&mut self, key: &str, value: PropertyValue) {
        match key {
            "Name" => {
                if let Some(s) = value.as_str() {
                    self.name = s.to_string();
                }
            }
            "Archivable" => {
                if let Some(b) = value.as_bool() {
                    self.archivable = b;
                }
            }
            "Position" => {
                if let Some(pos) = value.as_vector3() {
                    let mut cf = self
                        .properties
                        .get("CFrame")
                        .and_then(|v| v.as_cframe())
                        .unwrap_or_default();
                    cf.position = pos;
                    self.properties
                        .insert("CFrame".to_string(), PropertyValue::CFrame(cf));
                }
                self.properties.insert(key.to_string(), value);
            }
            "CFrame" => {
                if let Some(cf) = value.as_cframe() {
                    self.properties
                        .insert("Position".to_string(), PropertyValue::Vector3(cf.position));
                }
                self.properties.insert(key.to_string(), value);
            }
            _ => {
                self.properties.insert(key.to_string(), value);
            }
        }
        self.changed.fire(key.to_string());
    }

    pub fn get_attribute(&self, name: &str) -> Option<&PropertyValue> {
        self.attributes.get(name)
    }

    pub fn set_attribute(&mut self, name: impl Into<String>, value: PropertyValue) {
        let name = name.into();
        if matches!(value, PropertyValue::Nil) {
            self.attributes.remove(&name);
        } else {
            self.attributes.insert(name, value);
        }
    }

    pub fn get_attributes(&self) -> &HashMap<String, PropertyValue> {
        &self.attributes
    }
}

fn seed_default_properties(class_name: &str, props: &mut HashMap<String, PropertyValue>) {
    match class_name {
        "Part" | "MeshPart" | "WedgePart" | "CornerWedgePart" | "SpawnLocation" | "TrussPart" => {
            props.insert("Anchored".to_string(), PropertyValue::Bool(false));
            props.insert("CanCollide".to_string(), PropertyValue::Bool(true));
            props.insert("CanTouch".to_string(), PropertyValue::Bool(true));
            props.insert("CanQuery".to_string(), PropertyValue::Bool(true));
            props.insert("Transparency".to_string(), PropertyValue::Float(0.0));
            props.insert("Reflectance".to_string(), PropertyValue::Float(0.0));
            props.insert(
                "Color".to_string(),
                PropertyValue::Color3(Color3::from_rgb(163, 162, 165)),
            );
            props.insert(
                "Position".to_string(),
                PropertyValue::Vector3(Vector3::new(0.0, 0.5, 0.0)),
            );
            props.insert(
                "Size".to_string(),
                PropertyValue::Vector3(Vector3::new(4.0, 1.0, 2.0)),
            );
            props.insert(
                "CFrame".to_string(),
                PropertyValue::CFrame(CFrame::new(0.0, 0.5, 0.0)),
            );
            props.insert(
                "Velocity".to_string(),
                PropertyValue::Vector3(Vector3::ZERO),
            );
            props.insert("Massless".to_string(), PropertyValue::Bool(false));
            props.insert(
                "CollisionGroup".to_string(),
                PropertyValue::String("Default".to_string()),
            );
            props.insert(
                "Shape".to_string(),
                PropertyValue::String(format!("{:?}", PartType::Block)),
            );
        }
        "Humanoid" => {
            props.insert("Health".to_string(), PropertyValue::Float(100.0));
            props.insert("MaxHealth".to_string(), PropertyValue::Float(100.0));
            props.insert("WalkSpeed".to_string(), PropertyValue::Float(16.0));
            props.insert("JumpPower".to_string(), PropertyValue::Float(50.0));
            props.insert("JumpHeight".to_string(), PropertyValue::Float(7.2));
            props.insert("HipHeight".to_string(), PropertyValue::Float(2.0));
            props.insert("AutoRotate".to_string(), PropertyValue::Bool(true));
        }
        "Camera" => {
            props.insert(
                "CFrame".to_string(),
                PropertyValue::CFrame(CFrame::new(0.0, 20.0, 20.0)),
            );
            props.insert("Focus".to_string(), PropertyValue::CFrame(CFrame::IDENTITY));
            props.insert("FieldOfView".to_string(), PropertyValue::Float(70.0));
            props.insert(
                "ViewportSize".to_string(),
                PropertyValue::Vector2(Vector2::new(1920.0, 1080.0)),
            );
        }
        "Script" | "LocalScript" | "ModuleScript" => {
            props.insert("Source".to_string(), PropertyValue::String(String::new()));
            props.insert("Disabled".to_string(), PropertyValue::Bool(false));
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
        }
        "Sound" => {
            props.insert("SoundId".to_string(), PropertyValue::String(String::new()));
            props.insert("Volume".to_string(), PropertyValue::Float(0.5));
            props.insert("PlaybackSpeed".to_string(), PropertyValue::Float(1.0));
            props.insert("Looped".to_string(), PropertyValue::Bool(false));
            props.insert("Playing".to_string(), PropertyValue::Bool(false));
            props.insert("TimePosition".to_string(), PropertyValue::Float(0.0));
            props.insert("TimeLength".to_string(), PropertyValue::Float(0.0));
        }
        "IntValue" => {
            props.insert("Value".to_string(), PropertyValue::Int(0));
        }
        "NumberValue" => {
            props.insert("Value".to_string(), PropertyValue::Float(0.0));
        }
        "StringValue" => {
            props.insert("Value".to_string(), PropertyValue::String(String::new()));
        }
        "BoolValue" => {
            props.insert("Value".to_string(), PropertyValue::Bool(false));
        }
        "Vector3Value" => {
            props.insert("Value".to_string(), PropertyValue::Vector3(Vector3::ZERO));
        }
        "Color3Value" => {
            props.insert("Value".to_string(), PropertyValue::Color3(Color3::BLACK));
        }
        "ScreenGui" => {
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
            props.insert("DisplayOrder".to_string(), PropertyValue::Int(0));
            props.insert("IgnoreGuiInset".to_string(), PropertyValue::Bool(false));
            props.insert("ResetOnSpawn".to_string(), PropertyValue::Bool(true));
            props.insert(
                "ZIndexBehavior".to_string(),
                PropertyValue::String("Sibling".to_string()),
            );
            props.insert(
                "AbsolutePosition".to_string(),
                PropertyValue::Vector2(Vector2::ZERO),
            );
            props.insert(
                "AbsoluteSize".to_string(),
                PropertyValue::Vector2(Vector2::new(1920.0, 1080.0)),
            );
        }
        "BillboardGui" => {
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
            props.insert("AlwaysOnTop".to_string(), PropertyValue::Bool(false));
            props.insert("MaxDistance".to_string(), PropertyValue::Float(0.0));
            props.insert(
                "Size".to_string(),
                PropertyValue::UDim2(UDim2::from_offset(200, 50)),
            );
            props.insert(
                "StudsOffset".to_string(),
                PropertyValue::Vector3(Vector3::ZERO),
            );
            props.insert(
                "ZIndexBehavior".to_string(),
                PropertyValue::String("Sibling".to_string()),
            );
        }
        "SurfaceGui" => {
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
            props.insert("AlwaysOnTop".to_string(), PropertyValue::Bool(false));
            props.insert("Face".to_string(), PropertyValue::String("Front".to_string()));
            props.insert(
                "CanvasSize".to_string(),
                PropertyValue::Vector2(Vector2::new(800.0, 600.0)),
            );
            props.insert("PixelsPerStud".to_string(), PropertyValue::Float(50.0));
            props.insert(
                "ZIndexBehavior".to_string(),
                PropertyValue::String("Sibling".to_string()),
            );
        }
        "Frame" | "ScrollingFrame" | "CanvasGroup" | "ViewportFrame" | "TextLabel"
        | "TextButton" | "TextBox" | "ImageLabel" | "ImageButton" => {
            props.insert("Visible".to_string(), PropertyValue::Bool(true));
            props.insert(
                "Active".to_string(),
                PropertyValue::Bool(matches!(
                    class_name,
                    "TextButton" | "ImageButton" | "TextBox" | "ScrollingFrame"
                )),
            );
            props.insert(
                "Selectable".to_string(),
                PropertyValue::Bool(matches!(
                    class_name,
                    "TextButton" | "ImageButton" | "TextBox" | "ScrollingFrame"
                )),
            );
            props.insert(
                "ClipsDescendants".to_string(),
                PropertyValue::Bool(class_name == "ScrollingFrame" || class_name == "CanvasGroup"),
            );
            props.insert("AnchorPoint".to_string(), PropertyValue::Vector2(Vector2::ZERO));
            props.insert(
                "Position".to_string(),
                PropertyValue::UDim2(UDim2::from_offset(0, 0)),
            );
            props.insert(
                "Size".to_string(),
                PropertyValue::UDim2(UDim2::from_offset(100, 100)),
            );
            props.insert(
                "SizeConstraint".to_string(),
                PropertyValue::String("RelativeXY".to_string()),
            );
            props.insert(
                "AutomaticSize".to_string(),
                PropertyValue::String("None".to_string()),
            );
            props.insert(
                "BackgroundColor3".to_string(),
                PropertyValue::Color3(Color3::from_rgb(163, 162, 165)),
            );
            props.insert(
                "BackgroundTransparency".to_string(),
                PropertyValue::Float(0.0),
            );
            props.insert(
                "BorderColor3".to_string(),
                PropertyValue::Color3(Color3::from_rgb(27, 42, 53)),
            );
            props.insert("BorderSizePixel".to_string(), PropertyValue::Int(1));
            props.insert("Rotation".to_string(), PropertyValue::Float(0.0));
            props.insert("ZIndex".to_string(), PropertyValue::Int(1));
            props.insert("LayoutOrder".to_string(), PropertyValue::Int(0));
            props.insert(
                "AbsolutePosition".to_string(),
                PropertyValue::Vector2(Vector2::ZERO),
            );
            props.insert(
                "AbsoluteSize".to_string(),
                PropertyValue::Vector2(Vector2::new(100.0, 100.0)),
            );
            props.insert("AbsoluteRotation".to_string(), PropertyValue::Float(0.0));

            if class_name == "ScrollingFrame" {
                props.insert(
                    "CanvasPosition".to_string(),
                    PropertyValue::Vector2(Vector2::ZERO),
                );
                props.insert(
                    "CanvasSize".to_string(),
                    PropertyValue::UDim2(UDim2::from_scale(0.0, 2.0)),
                );
                props.insert("ScrollBarThickness".to_string(), PropertyValue::Int(12));
                props.insert("ScrollingEnabled".to_string(), PropertyValue::Bool(true));
            }
            if class_name == "CanvasGroup" {
                props.insert("GroupColor3".to_string(), PropertyValue::Color3(Color3::WHITE));
                props.insert("GroupTransparency".to_string(), PropertyValue::Float(0.0));
            }
            if matches!(class_name, "TextLabel" | "TextButton" | "TextBox") {
                props.insert(
                    "Text".to_string(),
                    PropertyValue::String(class_name.to_string()),
                );
                props.insert(
                    "TextColor3".to_string(),
                    PropertyValue::Color3(Color3::from_rgb(27, 42, 53)),
                );
                props.insert("TextTransparency".to_string(), PropertyValue::Float(0.0));
                props.insert("TextSize".to_string(), PropertyValue::Float(14.0));
                props.insert(
                    "Font".to_string(),
                    PropertyValue::String("SourceSans".to_string()),
                );
                props.insert("TextScaled".to_string(), PropertyValue::Bool(false));
                props.insert("TextWrapped".to_string(), PropertyValue::Bool(false));
                props.insert(
                    "TextXAlignment".to_string(),
                    PropertyValue::String("Center".to_string()),
                );
                props.insert(
                    "TextYAlignment".to_string(),
                    PropertyValue::String("Center".to_string()),
                );
                props.insert(
                    "TextStrokeColor3".to_string(),
                    PropertyValue::Color3(Color3::BLACK),
                );
                props.insert(
                    "TextStrokeTransparency".to_string(),
                    PropertyValue::Float(1.0),
                );
            }
            if matches!(class_name, "TextButton" | "ImageButton") {
                props.insert("AutoButtonColor".to_string(), PropertyValue::Bool(true));
                props.insert("Modal".to_string(), PropertyValue::Bool(false));
                props.insert("Selected".to_string(), PropertyValue::Bool(false));
            }
            if class_name == "TextBox" {
                props.insert(
                    "PlaceholderText".to_string(),
                    PropertyValue::String(String::new()),
                );
                props.insert("ClearTextOnFocus".to_string(), PropertyValue::Bool(true));
                props.insert("TextEditable".to_string(), PropertyValue::Bool(true));
            }
            if matches!(class_name, "ImageLabel" | "ImageButton") {
                props.insert("Image".to_string(), PropertyValue::String(String::new()));
                props.insert("ImageColor3".to_string(), PropertyValue::Color3(Color3::WHITE));
                props.insert("ImageTransparency".to_string(), PropertyValue::Float(0.0));
                props.insert(
                    "ScaleType".to_string(),
                    PropertyValue::String("Stretch".to_string()),
                );
            }
        }
        "UIListLayout" => {
            props.insert(
                "FillDirection".to_string(),
                PropertyValue::String("Vertical".to_string()),
            );
            props.insert("Padding".to_string(), PropertyValue::UDim(UDim::new(0.0, 0)));
            props.insert(
                "HorizontalAlignment".to_string(),
                PropertyValue::String("Left".to_string()),
            );
            props.insert(
                "VerticalAlignment".to_string(),
                PropertyValue::String("Top".to_string()),
            );
            props.insert(
                "SortOrder".to_string(),
                PropertyValue::String("LayoutOrder".to_string()),
            );
            props.insert(
                "AbsoluteContentSize".to_string(),
                PropertyValue::Vector2(Vector2::ZERO),
            );
        }
        "UIGridLayout" => {
            props.insert(
                "CellPadding".to_string(),
                PropertyValue::UDim2(UDim2::from_offset(5, 5)),
            );
            props.insert(
                "CellSize".to_string(),
                PropertyValue::UDim2(UDim2::from_offset(100, 100)),
            );
            props.insert(
                "FillDirection".to_string(),
                PropertyValue::String("Horizontal".to_string()),
            );
            props.insert("FillDirectionMaxCells".to_string(), PropertyValue::Int(0));
            props.insert(
                "SortOrder".to_string(),
                PropertyValue::String("LayoutOrder".to_string()),
            );
        }
        "UIPadding" => {
            props.insert(
                "PaddingTop".to_string(),
                PropertyValue::UDim(UDim::new(0.0, 0)),
            );
            props.insert(
                "PaddingBottom".to_string(),
                PropertyValue::UDim(UDim::new(0.0, 0)),
            );
            props.insert(
                "PaddingLeft".to_string(),
                PropertyValue::UDim(UDim::new(0.0, 0)),
            );
            props.insert(
                "PaddingRight".to_string(),
                PropertyValue::UDim(UDim::new(0.0, 0)),
            );
        }
        "UICorner" => {
            props.insert(
                "CornerRadius".to_string(),
                PropertyValue::UDim(UDim::new(0.0, 8)),
            );
        }
        "UIStroke" => {
            props.insert("Color".to_string(), PropertyValue::Color3(Color3::BLACK));
            props.insert("Thickness".to_string(), PropertyValue::Float(1.0));
            props.insert("Transparency".to_string(), PropertyValue::Float(0.0));
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
        }
        "UIGradient" => {
            props.insert("Color".to_string(), PropertyValue::Color3(Color3::WHITE));
            props.insert("Transparency".to_string(), PropertyValue::Float(0.0));
            props.insert("Rotation".to_string(), PropertyValue::Float(0.0));
            props.insert("Enabled".to_string(), PropertyValue::Bool(true));
        }
        "UIScale" => {
            props.insert("Scale".to_string(), PropertyValue::Float(1.0));
        }
        "UIAspectRatioConstraint" => {
            props.insert("AspectRatio".to_string(), PropertyValue::Float(1.0));
            props.insert(
                "DominantAxis".to_string(),
                PropertyValue::String("Width".to_string()),
            );
        }
        "UISizeConstraint" => {
            props.insert("MinSize".to_string(), PropertyValue::Vector2(Vector2::ZERO));
            props.insert(
                "MaxSize".to_string(),
                PropertyValue::Vector2(Vector2::new(f32::INFINITY, f32::INFINITY)),
            );
        }
        "UITextSizeConstraint" => {
            props.insert("MinTextSize".to_string(), PropertyValue::Int(1));
            props.insert("MaxTextSize".to_string(), PropertyValue::Int(100));
        }
        _ => {}
    }
}

#[derive(Debug, Clone)]
pub struct InstanceTree {
    root_id: InstanceId,
    instances: HashMap<InstanceId, Instance>,
    catalog: ApiCatalog,
}

impl Default for InstanceTree {
    fn default() -> Self {
        Self::new()
    }
}

impl InstanceTree {
    pub fn new() -> Self {
        let root = Instance::new("DataModel", "Game");
        let root_id = root.id;
        let mut instances = HashMap::new();
        instances.insert(root_id, root);
        Self {
            root_id,
            instances,
            catalog: ApiCatalog::builtin_roblox_catalog(),
        }
    }

    pub fn root_id(&self) -> InstanceId {
        self.root_id
    }

    pub fn catalog(&self) -> &ApiCatalog {
        &self.catalog
    }

    pub fn len(&self) -> usize {
        self.instances.len()
    }

    pub fn is_empty(&self) -> bool {
        self.instances.is_empty()
    }

    pub fn get(&self, id: InstanceId) -> Option<&Instance> {
        self.instances.get(&id)
    }

    pub fn get_mut(&mut self, id: InstanceId) -> Option<&mut Instance> {
        self.instances.get_mut(&id)
    }

    pub fn contains(&self, id: InstanceId) -> bool {
        self.instances.contains_key(&id)
    }

    pub fn create_instance(
        &mut self,
        class_name: impl Into<String>,
        name: impl Into<String>,
        parent: Option<InstanceId>,
    ) -> InstanceId {
        let inst = Instance::new(class_name, name);
        let id = inst.id;
        self.instances.insert(id, inst);
        if let Some(p_id) = parent {
            self.set_parent(id, Some(p_id));
        }
        id
    }

    pub fn set_parent(&mut self, child_id: InstanceId, new_parent: Option<InstanceId>) -> bool {
        if Some(child_id) == new_parent {
            return false;
        }
        if let Some(np) = new_parent {
            if !self.instances.contains_key(&np) || self.is_ancestor_of(child_id, np) {
                return false;
            }
        }

        let old_parent = self.instances.get(&child_id).and_then(|c| c.parent);
        if old_parent == new_parent {
            return true;
        }

        if let Some(op) = old_parent {
            if let Some(parent_inst) = self.instances.get_mut(&op) {
                parent_inst.children.retain(|&id| id != child_id);
                let removed_sig = parent_inst.child_removed.clone();
                removed_sig.fire(child_id);
            }
        }

        if let Some(child_inst) = self.instances.get_mut(&child_id) {
            child_inst.parent = new_parent;
            child_inst.changed.fire("Parent".to_string());
        } else {
            return false;
        }

        if let Some(np) = new_parent {
            if let Some(parent_inst) = self.instances.get_mut(&np) {
                if !parent_inst.children.contains(&child_id) {
                    parent_inst.children.push(child_id);
                }
                let added_sig = parent_inst.child_added.clone();
                added_sig.fire(child_id);
            }
        }

        true
    }

    pub fn get_children(&self, id: InstanceId) -> Vec<InstanceId> {
        self.instances
            .get(&id)
            .map(|i| i.children.clone())
            .unwrap_or_default()
    }

    pub fn get_descendants(&self, id: InstanceId) -> Vec<InstanceId> {
        let mut out = Vec::new();
        let mut stack = self.get_children(id);
        stack.reverse();
        while let Some(curr) = stack.pop() {
            out.push(curr);
            if let Some(inst) = self.instances.get(&curr) {
                for &child in inst.children.iter().rev() {
                    stack.push(child);
                }
            }
        }
        out
    }

    pub fn find_first_child(
        &self,
        parent_id: InstanceId,
        name: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let parent = self.instances.get(&parent_id)?;
        for &child_id in &parent.children {
            if let Some(child) = self.instances.get(&child_id) {
                if child.name == name {
                    return Some(child_id);
                }
            }
        }
        if recursive {
            for &child_id in &parent.children {
                if let Some(found) = self.find_first_child(child_id, name, true) {
                    return Some(found);
                }
            }
        }
        None
    }

    pub fn find_first_child_of_class(
        &self,
        parent_id: InstanceId,
        class_name: &str,
    ) -> Option<InstanceId> {
        let parent = self.instances.get(&parent_id)?;
        for &child_id in &parent.children {
            if let Some(child) = self.instances.get(&child_id) {
                if child.class_name == class_name {
                    return Some(child_id);
                }
            }
        }
        None
    }

    pub fn find_first_child_which_is_a(
        &self,
        parent_id: InstanceId,
        class_name: &str,
        recursive: bool,
    ) -> Option<InstanceId> {
        let parent = self.instances.get(&parent_id)?;
        for &child_id in &parent.children {
            if self.is_a(child_id, class_name) {
                return Some(child_id);
            }
        }
        if recursive {
            for &child_id in &parent.children {
                if let Some(found) = self.find_first_child_which_is_a(child_id, class_name, true) {
                    return Some(found);
                }
            }
        }
        None
    }

    pub fn wait_for_child(&self, parent_id: InstanceId, name: &str) -> Option<InstanceId> {
        self.find_first_child(parent_id, name, false)
    }

    pub fn is_a(&self, id: InstanceId, target_class: &str) -> bool {
        let Some(inst) = self.instances.get(&id) else {
            return false;
        };
        if inst.class_name == target_class || target_class == "Instance" {
            return true;
        }
        self.catalog.is_a(&inst.class_name, target_class)
    }

    pub fn is_descendant_of(&self, id: InstanceId, ancestor_id: InstanceId) -> bool {
        let mut current = self.instances.get(&id).and_then(|i| i.parent);
        let mut depth = 0;
        while let Some(curr_id) = current {
            if curr_id == ancestor_id {
                return true;
            }
            if depth > 256 {
                break;
            }
            current = self.instances.get(&curr_id).and_then(|i| i.parent);
            depth += 1;
        }
        false
    }

    pub fn is_ancestor_of(&self, ancestor_id: InstanceId, descendant_id: InstanceId) -> bool {
        self.is_descendant_of(descendant_id, ancestor_id)
    }

    pub fn get_full_name(&self, id: InstanceId) -> String {
        let mut chain = Vec::new();
        let mut current = Some(id);
        let mut depth = 0;
        while let Some(curr_id) = current {
            if curr_id == self.root_id {
                break;
            }
            if let Some(inst) = self.instances.get(&curr_id) {
                chain.push(inst.name.clone());
                current = inst.parent;
            } else {
                break;
            }
            depth += 1;
            if depth > 256 {
                break;
            }
        }
        chain.reverse();
        if chain.is_empty() {
            "Game".to_string()
        } else {
            chain.join(".")
        }
    }

    pub fn clone_instance(&mut self, id: InstanceId) -> Option<InstanceId> {
        let inst = self.instances.get(&id)?.clone();
        if !inst.archivable {
            return None;
        }
        let new_id = self.create_instance(inst.class_name.clone(), inst.name.clone(), None);
        if let Some(new_inst) = self.instances.get_mut(&new_id) {
            new_inst.properties = inst.properties.clone();
            new_inst.attributes = inst.attributes.clone();
            new_inst.archivable = inst.archivable;
        }
        for child_id in inst.children {
            if let Some(cloned_child) = self.clone_instance(child_id) {
                self.set_parent(cloned_child, Some(new_id));
            }
        }
        Some(new_id)
    }

    pub fn destroy(&mut self, id: InstanceId) -> bool {
        if id == self.root_id || !self.instances.contains_key(&id) {
            return false;
        }
        let descendants = self.get_descendants(id);
        if let Some(inst) = self.instances.get(&id) {
            inst.destroying.fire(id);
        }
        for &desc_id in descendants.iter().rev() {
            if let Some(d_inst) = self.instances.get(&desc_id) {
                d_inst.destroying.fire(desc_id);
            }
            self.instances.remove(&desc_id);
        }
        self.set_parent(id, None);
        self.instances.remove(&id);
        true
    }

    pub fn clear_all_children(&mut self, id: InstanceId) {
        let children = self.get_children(id);
        for child in children {
            self.destroy(child);
        }
    }
}

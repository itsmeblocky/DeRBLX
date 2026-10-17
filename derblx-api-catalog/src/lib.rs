pub mod importer;

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiCatalog {
    #[serde(rename = "Version", default = "default_version")]
    pub version: u32,
    #[serde(rename = "Classes", default)]
    pub classes: Vec<ClassDescriptor>,
    #[serde(rename = "Enums", default)]
    pub enums: Vec<EnumDescriptor>,
}

fn default_version() -> u32 {
    1
}

impl Default for ApiCatalog {
    fn default() -> Self {
        Self {
            version: 1,
            classes: Vec::new(),
            enums: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ClassDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Superclass", default = "default_superclass")]
    pub superclass: String,
    #[serde(rename = "MemoryCategory", default)]
    pub memory_category: String,
    #[serde(rename = "Members", default)]
    pub members: Vec<MemberDescriptor>,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

fn default_superclass() -> String {
    "Instance".to_string()
}

impl ClassDescriptor {
    pub fn is_service(&self) -> bool {
        self.tags.iter().any(|t| t == "Service")
    }

    pub fn is_not_creatable(&self) -> bool {
        self.tags.iter().any(|t| t == "NotCreatable")
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "MemberType")]
pub enum MemberDescriptor {
    Property(PropertyDescriptor),
    Function(FunctionDescriptor),
    Event(EventDescriptor),
    Callback(CallbackDescriptor),
}

impl MemberDescriptor {
    pub fn name(&self) -> &str {
        match self {
            MemberDescriptor::Property(p) => &p.name,
            MemberDescriptor::Function(f) => &f.name,
            MemberDescriptor::Event(e) => &e.name,
            MemberDescriptor::Callback(c) => &c.name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PropertyDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Category", default)]
    pub category: String,
    #[serde(rename = "ValueType")]
    pub value_type: TypeDescriptor,
    #[serde(rename = "Serialization", default)]
    pub serialization: SerializationInfo,
    #[serde(rename = "Security", default)]
    pub security: SecurityCapabilities,
    #[serde(rename = "ThreadSafety", default)]
    pub thread_safety: String,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FunctionDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Parameters", default)]
    pub parameters: Vec<ParameterDescriptor>,
    #[serde(rename = "ReturnType")]
    pub return_type: TypeDescriptor,
    #[serde(rename = "Security", default)]
    pub security: String,
    #[serde(rename = "ThreadSafety", default)]
    pub thread_safety: String,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EventDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Parameters", default)]
    pub parameters: Vec<ParameterDescriptor>,
    #[serde(rename = "Security", default)]
    pub security: String,
    #[serde(rename = "ThreadSafety", default)]
    pub thread_safety: String,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CallbackDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Parameters", default)]
    pub parameters: Vec<ParameterDescriptor>,
    #[serde(rename = "ReturnType")]
    pub return_type: TypeDescriptor,
    #[serde(rename = "Security", default)]
    pub security: String,
    #[serde(rename = "ThreadSafety", default)]
    pub thread_safety: String,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ParameterDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Type")]
    pub param_type: TypeDescriptor,
    #[serde(rename = "Default", default)]
    pub default_value: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TypeDescriptor {
    #[serde(rename = "Category", default)]
    pub category: String,
    #[serde(rename = "Name", default)]
    pub name: String,
}

impl TypeDescriptor {
    pub fn primitive(name: &str) -> Self {
        Self {
            category: "Primitive".to_string(),
            name: name.to_string(),
        }
    }

    pub fn data_type(name: &str) -> Self {
        Self {
            category: "DataType".to_string(),
            name: name.to_string(),
        }
    }

    pub fn class(name: &str) -> Self {
        Self {
            category: "Class".to_string(),
            name: name.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SerializationInfo {
    #[serde(rename = "CanLoad", default)]
    pub can_load: bool,
    #[serde(rename = "CanSave", default)]
    pub can_save: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SecurityCapabilities {
    Simple(String),
    ReadWrite {
        #[serde(rename = "Read")]
        read: String,
        #[serde(rename = "Write")]
        write: String,
    },
}

impl Default for SecurityCapabilities {
    fn default() -> Self {
        SecurityCapabilities::Simple("None".to_string())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnumDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Items", default)]
    pub items: Vec<EnumItemDescriptor>,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EnumItemDescriptor {
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "Value")]
    pub value: i32,
    #[serde(rename = "Tags", default)]
    pub tags: Vec<String>,
}

impl ApiCatalog {
    pub fn builtin_roblox_catalog() -> Self {
        importer::build_default_catalog()
    }

    pub fn class_map(&self) -> HashMap<&str, &ClassDescriptor> {
        self.classes.iter().map(|c| (c.name.as_str(), c)).collect()
    }

    pub fn get_class(&self, name: &str) -> Option<&ClassDescriptor> {
        self.classes.iter().find(|c| c.name == name)
    }

    pub fn service_classes(&self) -> Vec<&ClassDescriptor> {
        self.classes.iter().filter(|c| c.is_service()).collect()
    }

    pub fn is_a(&self, class_name: &str, target_class: &str) -> bool {
        if class_name == target_class {
            return true;
        }
        let map = self.class_map();
        let mut current = class_name;
        let mut depth = 0;
        while let Some(desc) = map.get(current) {
            if desc.superclass == target_class {
                return true;
            }
            if desc.superclass == "<<<ROOT>>>" || desc.superclass.is_empty() || depth > 64 {
                break;
            }
            current = &desc.superclass;
            depth += 1;
        }
        false
    }
}

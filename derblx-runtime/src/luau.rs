use crate::datamodel::DataModel;
use crate::types::{
    BrickColor, CFrame, Color3, EasingDirection, EasingStyle, InstanceId, MessageType,
    PropertyValue, TweenInfo, UDim, UDim2, Vector2, Vector3,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub enum LuaValue {
    Nil,
    Bool(bool),
    Number(f64),
    String(String),
    Vector2(Vector2),
    Vector3(Vector3),
    Color3(Color3),
    BrickColor(BrickColor),
    CFrame(CFrame),
    UDim(UDim),
    UDim2(UDim2),
    TweenInfo(TweenInfo),
    Instance(InstanceId),
    Service(String, InstanceId),
    DataStore { name: String, scope: String },
    Tween(u64),
    Table(HashMap<String, LuaValue>),
    Array(Vec<LuaValue>),
}

impl LuaValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Number(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        self.as_f64().map(|n| n as i64)
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_instance_id(&self) -> Option<InstanceId> {
        match self {
            Self::Instance(id) | Self::Service(_, id) => Some(*id),
            _ => None,
        }
    }

    pub fn to_property_value(&self) -> PropertyValue {
        match self {
            Self::Nil => PropertyValue::Nil,
            Self::Bool(b) => PropertyValue::Bool(*b),
            Self::Number(n) => {
                if (n.fract()).abs() < 1e-9 {
                    PropertyValue::Float(*n)
                } else {
                    PropertyValue::Float(*n)
                }
            }
            Self::String(s) => PropertyValue::String(s.clone()),
            Self::Vector2(v) => PropertyValue::Vector2(*v),
            Self::Vector3(v) => PropertyValue::Vector3(*v),
            Self::Color3(c) => PropertyValue::Color3(*c),
            Self::BrickColor(b) => PropertyValue::BrickColor(b.clone()),
            Self::CFrame(cf) => PropertyValue::CFrame(*cf),
            Self::UDim(u) => PropertyValue::UDim(*u),
            Self::UDim2(u) => PropertyValue::UDim2(*u),
            Self::Instance(id) | Self::Service(_, id) => PropertyValue::InstanceRef(Some(*id)),
            Self::Array(items) => {
                PropertyValue::Array(items.iter().map(|i| i.to_property_value()).collect())
            }
            Self::Table(map) => PropertyValue::Dictionary(
                map.iter()
                    .map(|(k, v)| (k.clone(), v.to_property_value()))
                    .collect(),
            ),
            Self::TweenInfo(_) | Self::DataStore { .. } | Self::Tween(_) => PropertyValue::Nil,
        }
    }

    pub fn from_property_value(pv: PropertyValue) -> Self {
        match pv {
            PropertyValue::Nil => Self::Nil,
            PropertyValue::Bool(b) => Self::Bool(b),
            PropertyValue::Int(i) => Self::Number(i as f64),
            PropertyValue::Float(f) => Self::Number(f),
            PropertyValue::String(s) => Self::String(s),
            PropertyValue::Vector2(v) => Self::Vector2(v),
            PropertyValue::Vector3(v) => Self::Vector3(v),
            PropertyValue::CFrame(cf) => Self::CFrame(cf),
            PropertyValue::Color3(c) => Self::Color3(c),
            PropertyValue::BrickColor(b) => Self::BrickColor(b),
            PropertyValue::UDim(u) => Self::UDim(u),
            PropertyValue::UDim2(u) => Self::UDim2(u),
            PropertyValue::NumberRange(r) => Self::Number(r.max as f64),
            PropertyValue::PhysicalProperties(pp) => Self::Number(pp.density as f64),
            PropertyValue::InstanceRef(Some(id)) => Self::Instance(id),
            PropertyValue::InstanceRef(None) => Self::Nil,
            PropertyValue::Array(arr) => {
                Self::Array(arr.into_iter().map(Self::from_property_value).collect())
            }
            PropertyValue::Dictionary(map) => Self::Table(
                map.into_iter()
                    .map(|(k, v)| (k, Self::from_property_value(v)))
                    .collect(),
            ),
        }
    }

    pub fn display_string(&self) -> String {
        match self {
            Self::Nil => "nil".to_string(),
            Self::Bool(b) => b.to_string(),
            Self::Number(n) => {
                if (n.fract()).abs() < 1e-9 {
                    format!("{}", *n as i64)
                } else {
                    format!("{}", n)
                }
            }
            Self::String(s) => s.clone(),
            Self::Vector2(v) => format!("{}, {}", v.x, v.y),
            Self::Vector3(v) => format!("{}, {}, {}", v.x, v.y, v.z),
            Self::Color3(c) => format!("{}, {}, {}", c.r, c.g, c.b),
            Self::BrickColor(b) => b.name.clone(),
            Self::CFrame(cf) => {
                format!("{}, {}, {}", cf.position.x, cf.position.y, cf.position.z)
            }
            Self::UDim(u) => format!("{}, {}", u.scale, u.offset),
            Self::UDim2(u) => format!(
                "{{{}, {}}}, {{{}, {}}}",
                u.x.scale, u.x.offset, u.y.scale, u.y.offset
            ),
            Self::TweenInfo(ti) => format!("TweenInfo(time={})", ti.time),
            Self::Instance(id) => format!("Instance({})", id),
            Self::Service(name, id) => format!("Service({}: {})", name, id),
            Self::DataStore { name, scope } => format!("DataStore({}/{})", name, scope),
            Self::Tween(id) => format!("Tween({})", id),
            Self::Table(m) => format!("table({} keys)", m.len()),
            Self::Array(a) => format!("array({} items)", a.len()),
        }
    }
}

pub struct LuauRuntime {
    pub datamodel: Arc<Mutex<DataModel>>,
    pub globals: HashMap<String, LuaValue>,
}

impl LuauRuntime {
    pub fn new(datamodel: Arc<Mutex<DataModel>>) -> Self {
        let mut globals = HashMap::new();
        if let Ok(dm) = datamodel.lock() {
            globals.insert("game".to_string(), LuaValue::Instance(dm.root_id()));
            globals.insert(
                "workspace".to_string(),
                LuaValue::Service("Workspace".to_string(), dm.workspace.instance_id),
            );
            globals.insert(
                "Workspace".to_string(),
                LuaValue::Service("Workspace".to_string(), dm.workspace.instance_id),
            );
        }
        Self { datamodel, globals }
    }

    pub fn set_global(&mut self, name: impl Into<String>, value: LuaValue) {
        self.globals.insert(name.into(), value);
    }

    pub fn get_global(&self, name: &str) -> Option<&LuaValue> {
        self.globals.get(name)
    }

    /// Discovers and executes all enabled `Script` and `LocalScript` instances in the `DataModel`.
    pub fn run_place_scripts(&mut self) -> Vec<(String, Result<LuaValue, String>)> {
        let scripts_to_run: Vec<(InstanceId, String, String)> = {
            let Ok(dm) = self.datamodel.lock() else {
                return Vec::new();
            };
            let mut list = Vec::new();
            for id in dm.tree.get_descendants(dm.root_id()) {
                let Some(inst) = dm.tree.get(id) else {
                    continue;
                };
                if inst.class_name != "Script" && inst.class_name != "LocalScript" {
                    continue;
                }
                let disabled = inst
                    .get_property("Disabled")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                if disabled {
                    continue;
                }
                let source = inst
                    .get_property("Source")
                    .and_then(|v| v.into_string())
                    .unwrap_or_default()
                    .trim()
                    .to_string();
                if source.is_empty() {
                    continue;
                }
                let full_name = dm.tree.get_full_name(id);
                list.push((id, full_name, source));
            }
            list
        };

        let mut results = Vec::with_capacity(scripts_to_run.len());
        for (script_id, full_name, source) in scripts_to_run {
            self.set_global("script", LuaValue::Instance(script_id));
            let res = self.execute(&source);
            results.push((full_name, res));
        }
        results
    }

    pub fn execute(&mut self, script_source: &str) -> Result<LuaValue, String> {
        let mut last_value = LuaValue::Nil;
        for raw_line in script_source.lines() {
            let line = strip_lua_comment(raw_line).trim();
            if line.is_empty() || line == "end" {
                continue;
            }
            let stmt = line.strip_suffix(';').unwrap_or(line).trim();
            if let Some(ret_expr) = stmt.strip_prefix("return ") {
                return self.eval_expr(ret_expr.trim());
            }
            if stmt == "return" {
                return Ok(LuaValue::Nil);
            }
            last_value = self.exec_statement(stmt)?;
        }
        Ok(last_value)
    }

    fn exec_statement(&mut self, stmt: &str) -> Result<LuaValue, String> {
        if let Some(rest) = stmt.strip_prefix("local ") {
            let rest = rest.trim();
            if let Some(eq_pos) = find_top_level_char(rest, '=') {
                let var_name = rest[..eq_pos].trim().to_string();
                let rhs = rest[eq_pos + 1..].trim();
                let val = self.eval_expr(rhs)?;
                self.globals.insert(var_name, val.clone());
                return Ok(val);
            } else {
                self.globals.insert(rest.to_string(), LuaValue::Nil);
                return Ok(LuaValue::Nil);
            }
        }

        if let Some(eq_pos) = find_top_level_assignment(stmt) {
            let lhs = stmt[..eq_pos].trim();
            let rhs = stmt[eq_pos + 1..].trim();
            let val = self.eval_expr(rhs)?;

            if let Some(dot_pos) = lhs.rfind('.') {
                let target_expr = lhs[..dot_pos].trim();
                let prop_name = lhs[dot_pos + 1..].trim();
                let target_val = self.eval_expr(target_expr)?;
                self.assign_property(&target_val, prop_name, val.clone())?;
                return Ok(val);
            } else {
                self.globals.insert(lhs.to_string(), val.clone());
                return Ok(val);
            }
        }

        self.eval_expr(stmt)
    }

    pub fn eval_expr(&mut self, expr: &str) -> Result<LuaValue, String> {
        let expr = expr.trim();
        if expr.is_empty() || expr == "nil" {
            return Ok(LuaValue::Nil);
        }
        if expr == "true" {
            return Ok(LuaValue::Bool(true));
        }
        if expr == "false" {
            return Ok(LuaValue::Bool(false));
        }
        if (expr.starts_with('"') && expr.ends_with('"'))
            || (expr.starts_with('\'') && expr.ends_with('\''))
        {
            return Ok(LuaValue::String(expr[1..expr.len() - 1].to_string()));
        }
        if let Ok(num) = expr.parse::<f64>() {
            return Ok(LuaValue::Number(num));
        }
        if expr.starts_with('{') && expr.ends_with('}') {
            return self.parse_table_literal(&expr[1..expr.len() - 1]);
        }
        if let Some(val) = self.globals.get(expr) {
            return Ok(val.clone());
        }

        // Handle top-level binary + / - / * / ==
        if let Some(eq_idx) = find_top_level_double_eq(expr) {
            let left = self.eval_expr(&expr[..eq_idx])?;
            let right = self.eval_expr(&expr[eq_idx + 2..])?;
            return Ok(LuaValue::Bool(left == right));
        }

        // Handle method call `receiver:Method(args...)`
        if let Some((recv_str, method_name, args_str)) = split_method_call(expr) {
            let recv = self.eval_expr(recv_str)?;
            let args = self.eval_arg_list(args_str)?;
            return self.invoke_method(recv, method_name, args);
        }

        // Handle function / constructor call `Func(args...)`
        if let Some((func_name, args_str)) = split_function_call(expr) {
            let args = self.eval_arg_list(args_str)?;
            return self.invoke_function(func_name, args);
        }

        // Handle property access `target.Property`
        if let Some(dot_pos) = expr.rfind('.') {
            let target_str = expr[..dot_pos].trim();
            let prop_name = expr[dot_pos + 1..].trim();
            let target = self.eval_expr(target_str)?;
            return self.read_property(&target, prop_name);
        }

        Err(format!("Unable to evaluate Luau expression: '{}'", expr))
    }

    fn parse_table_literal(&mut self, inner: &str) -> Result<LuaValue, String> {
        let parts = split_top_level_commas(inner);
        let mut map = HashMap::new();
        let mut arr = Vec::new();
        let mut is_dict = false;

        for part in parts {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if let Some(eq) = find_top_level_char(part, '=') {
                is_dict = true;
                let key = part[..eq].trim().trim_matches('"').trim_matches('\'');
                let val = self.eval_expr(part[eq + 1..].trim())?;
                map.insert(key.to_string(), val);
            } else {
                arr.push(self.eval_expr(part)?);
            }
        }

        if is_dict || arr.is_empty() {
            Ok(LuaValue::Table(map))
        } else {
            Ok(LuaValue::Array(arr))
        }
    }

    fn eval_arg_list(&mut self, args_str: &str) -> Result<Vec<LuaValue>, String> {
        let trimmed = args_str.trim();
        if trimmed.is_empty() {
            return Ok(Vec::new());
        }
        let parts = split_top_level_commas(trimmed);
        let mut out = Vec::with_capacity(parts.len());
        for p in parts {
            out.push(self.eval_expr(p.trim())?);
        }
        Ok(out)
    }

    fn invoke_function(&mut self, func_name: &str, args: Vec<LuaValue>) -> Result<LuaValue, String> {
        match func_name {
            "print" | "warn" => {
                let text = args
                    .iter()
                    .map(|a| a.display_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                let msg_type = if func_name == "warn" {
                    MessageType::MessageWarning
                } else {
                    MessageType::MessageOutput
                };
                if let Ok(mut dm) = self.datamodel.lock() {
                    let ts = dm.workspace.distributed_game_time;
                    dm.log_service.log(text, msg_type, ts);
                }
                Ok(LuaValue::Nil)
            }
            "Instance.new" => {
                let class_name = args
                    .first()
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| "Instance.new requires a className string".to_string())?
                    .to_string();
                let parent_id = args.get(1).and_then(|v| v.as_instance_id());
                let mut dm = self.datamodel.lock().map_err(|e| e.to_string())?;
                let id = dm.instance_new(&class_name, parent_id);
                Ok(LuaValue::Instance(id))
            }
            "Vector3.new" => {
                let x = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let y = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let z = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                Ok(LuaValue::Vector3(Vector3::new(x, y, z)))
            }
            "Vector2.new" => {
                let x = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let y = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                Ok(LuaValue::Vector2(Vector2::new(x, y)))
            }
            "Color3.new" => {
                let r = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let g = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let b = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                Ok(LuaValue::Color3(Color3::new(r, g, b)))
            }
            "Color3.fromRGB" => {
                let r = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as u8;
                let g = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as u8;
                let b = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as u8;
                Ok(LuaValue::Color3(Color3::from_rgb(r, g, b)))
            }
            "BrickColor.new" => {
                let name = args
                    .first()
                    .and_then(|v| v.as_str())
                    .unwrap_or("Medium stone grey");
                Ok(LuaValue::BrickColor(BrickColor::from_name(name)))
            }
            "CFrame.new" => {
                let x = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let y = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let z = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                Ok(LuaValue::CFrame(CFrame::new(x, y, z)))
            }
            "UDim.new" => {
                let s = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let o = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                Ok(LuaValue::UDim(UDim::new(s, o)))
            }
            "UDim2.new" => {
                let xs = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let xo = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let ys = args.get(2).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let yo = args.get(3).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                Ok(LuaValue::UDim2(UDim2::new(xs, xo, ys, yo)))
            }
            "UDim2.fromScale" => {
                let xs = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                let ys = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                Ok(LuaValue::UDim2(UDim2::from_scale(xs, ys)))
            }
            "UDim2.fromOffset" => {
                let xo = args.first().and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                let yo = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0) as i32;
                Ok(LuaValue::UDim2(UDim2::from_offset(xo, yo)))
            }
            "TweenInfo.new" => {
                let time = args.first().and_then(|v| v.as_f64()).unwrap_or(1.0);
                Ok(LuaValue::TweenInfo(TweenInfo::new(
                    time,
                    EasingStyle::Quad,
                    EasingDirection::Out,
                    0,
                    false,
                    0.0,
                )))
            }
            "task.wait" | "wait" => {
                let dt = args.first().and_then(|v| v.as_f64()).unwrap_or(1.0 / 60.0);
                let mut dm = self.datamodel.lock().map_err(|e| e.to_string())?;
                dm.step(dt);
                Ok(LuaValue::Number(dt))
            }
            _ => Err(format!("Unknown Luau function '{}'", func_name)),
        }
    }

    fn invoke_method(
        &mut self,
        receiver: LuaValue,
        method: &str,
        args: Vec<LuaValue>,
    ) -> Result<LuaValue, String> {
        let mut dm = self.datamodel.lock().map_err(|e| e.to_string())?;

        match &receiver {
            LuaValue::Instance(id) if *id == dm.root_id() => match method {
                "GetService" => {
                    let svc_name = args
                        .first()
                        .and_then(|v| v.as_str())
                        .ok_or_else(|| "GetService requires service name".to_string())?;
                    let canonical = crate::services::normalize_service_name(svc_name).to_string();
                    let svc_id = dm
                        .get_service(&canonical)
                        .ok_or_else(|| format!("Unknown service '{}'", svc_name))?;
                    return Ok(LuaValue::Service(canonical, svc_id));
                }
                "FindService" => {
                    let svc_name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    let canonical = crate::services::normalize_service_name(svc_name).to_string();
                    return Ok(match dm.find_service(&canonical) {
                        Some(svc_id) => LuaValue::Service(canonical, svc_id),
                        None => LuaValue::Nil,
                    });
                }
                "IsLoaded" => return Ok(LuaValue::Bool(dm.is_loaded())),
                _ => {}
            },
            LuaValue::Service(svc_name, svc_id) => {
                match (svc_name.as_str(), method) {
                    ("Workspace", "GetServerTimeNow") => {
                        return Ok(LuaValue::Number(dm.workspace.get_server_time_now()));
                    }
                    ("Workspace", "GetRealPhysicsFPS") => {
                        return Ok(LuaValue::Number(dm.workspace.get_real_physics_fps()));
                    }
                    ("Players", "AddPlayer") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(1);
                        let name = args
                            .get(1)
                            .and_then(|v| v.as_str())
                            .unwrap_or("Player")
                            .to_string();
                        let display = args
                            .get(2)
                            .and_then(|v| v.as_str())
                            .unwrap_or(&name)
                            .to_string();
                        let ws_id = dm.workspace.instance_id;
                        let DataModel {
                            ref mut players,
                            ref mut tree,
                            ..
                        } = *dm;
                        let pid = players.add_player(tree, ws_id, uid, name, display)?;
                        return Ok(LuaValue::Instance(pid));
                    }
                    ("Players", "GetPlayers") => {
                        let list = dm
                            .players
                            .get_players()
                            .into_iter()
                            .map(|p| LuaValue::Instance(p.instance_id))
                            .collect();
                        return Ok(LuaValue::Array(list));
                    }
                    ("Players", "GetPlayerByUserId") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        return Ok(match dm.players.get_player_by_user_id(uid) {
                            Some(p) => LuaValue::Instance(p.instance_id),
                            None => LuaValue::Nil,
                        });
                    }
                    ("Players", "GetNameFromUserIdAsync") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        return Ok(LuaValue::String(dm.players.get_name_from_user_id_async(uid)));
                    }
                    ("Lighting", "GetMinutesAfterMidnight") => {
                        return Ok(LuaValue::Number(dm.lighting.get_minutes_after_midnight()));
                    }
                    ("Lighting", "SetMinutesAfterMidnight") => {
                        let mins = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0);
                        dm.lighting.set_minutes_after_midnight(mins);
                        return Ok(LuaValue::Nil);
                    }
                    ("RunService", "IsClient") => return Ok(LuaValue::Bool(dm.run_service.is_client())),
                    ("RunService", "IsServer") => return Ok(LuaValue::Bool(dm.run_service.is_server())),
                    ("RunService", "IsStudio") => return Ok(LuaValue::Bool(dm.run_service.is_studio())),
                    ("RunService", "IsRunning") => {
                        return Ok(LuaValue::Bool(dm.run_service.is_running()))
                    }
                    ("CollectionService", "AddTag") => {
                        let inst_id = args
                            .first()
                            .and_then(|v| v.as_instance_id())
                            .ok_or_else(|| "AddTag requires an Instance".to_string())?;
                        let tag = args.get(1).and_then(|v| v.as_str()).unwrap_or("");
                        dm.collection_service.add_tag(inst_id, tag);
                        return Ok(LuaValue::Nil);
                    }
                    ("CollectionService", "RemoveTag") => {
                        let inst_id = args
                            .first()
                            .and_then(|v| v.as_instance_id())
                            .ok_or_else(|| "RemoveTag requires an Instance".to_string())?;
                        let tag = args.get(1).and_then(|v| v.as_str()).unwrap_or("");
                        dm.collection_service.remove_tag(inst_id, tag);
                        return Ok(LuaValue::Nil);
                    }
                    ("CollectionService", "HasTag") => {
                        let inst_id = args
                            .first()
                            .and_then(|v| v.as_instance_id())
                            .ok_or_else(|| "HasTag requires an Instance".to_string())?;
                        let tag = args.get(1).and_then(|v| v.as_str()).unwrap_or("");
                        return Ok(LuaValue::Bool(dm.collection_service.has_tag(inst_id, tag)));
                    }
                    ("CollectionService", "GetTagged") => {
                        let tag = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        let ids = dm
                            .collection_service
                            .get_tagged(tag)
                            .into_iter()
                            .map(LuaValue::Instance)
                            .collect();
                        return Ok(LuaValue::Array(ids));
                    }
                    ("PhysicsService", "RegisterCollisionGroup") => {
                        let name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        dm.physics_service.register_collision_group(name)?;
                        return Ok(LuaValue::Nil);
                    }
                    ("PhysicsService", "IsCollisionGroupRegistered") => {
                        let name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        return Ok(LuaValue::Bool(
                            dm.physics_service.is_collision_group_registered(name),
                        ));
                    }
                    ("PhysicsService", "CollisionGroupSetCollidable") => {
                        let g1 = args.first().and_then(|v| v.as_str()).unwrap_or("Default");
                        let g2 = args.get(1).and_then(|v| v.as_str()).unwrap_or("Default");
                        let col = args.get(2).and_then(|v| v.as_bool()).unwrap_or(true);
                        dm.physics_service
                            .collision_group_set_collidable(g1, g2, col)?;
                        return Ok(LuaValue::Nil);
                    }
                    ("PhysicsService", "CollisionGroupsAreCollidable") => {
                        let g1 = args.first().and_then(|v| v.as_str()).unwrap_or("Default");
                        let g2 = args.get(1).and_then(|v| v.as_str()).unwrap_or("Default");
                        return Ok(LuaValue::Bool(
                            dm.physics_service.collision_groups_are_collidable(g1, g2),
                        ));
                    }
                    ("Debris", "AddItem") => {
                        let inst_id = args
                            .first()
                            .and_then(|v| v.as_instance_id())
                            .ok_or_else(|| "Debris:AddItem requires an Instance".to_string())?;
                        let lifetime = args.get(1).and_then(|v| v.as_f64());
                        dm.debris.add_item(inst_id, lifetime);
                        return Ok(LuaValue::Nil);
                    }
                    ("DataStoreService", "GetDataStore") => {
                        let name = args
                            .first()
                            .and_then(|v| v.as_str())
                            .unwrap_or("DefaultStore")
                            .to_string();
                        let scope = args
                            .get(1)
                            .and_then(|v| v.as_str())
                            .unwrap_or("global")
                            .to_string();
                        dm.data_store_service.get_data_store(&name, Some(&scope));
                        return Ok(LuaValue::DataStore { name, scope });
                    }
                    ("HttpService", "GenerateGUID") => {
                        let wrap = args.first().and_then(|v| v.as_bool()).unwrap_or(true);
                        return Ok(LuaValue::String(dm.http_service.generate_guid(wrap)));
                    }
                    ("HttpService", "UrlEncode") => {
                        let input = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        return Ok(LuaValue::String(dm.http_service.url_encode(input)));
                    }
                    ("TweenService", "Create") => {
                        let target_id = args
                            .first()
                            .and_then(|v| v.as_instance_id())
                            .ok_or_else(|| "TweenService:Create requires target Instance".to_string())?;
                        let ti = match args.get(1) {
                            Some(LuaValue::TweenInfo(t)) => *t,
                            _ => TweenInfo::default(),
                        };
                        let mut goals = HashMap::new();
                        if let Some(LuaValue::Table(tbl)) = args.get(2) {
                            for (k, v) in tbl {
                                goals.insert(k.clone(), v.to_property_value());
                            }
                        }
                        let DataModel {
                            ref mut tween_service,
                            ref tree,
                            ..
                        } = *dm;
                        let tid = tween_service.create(tree, target_id, ti, goals);
                        return Ok(LuaValue::Tween(tid));
                    }
                    ("BadgeService", "AwardBadge") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        let bid = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0);
                        return Ok(LuaValue::Bool(dm.badge_service.award_badge(uid, bid)));
                    }
                    ("BadgeService", "UserHasBadgeAsync") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        let bid = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0);
                        return Ok(LuaValue::Bool(
                            dm.badge_service.user_has_badge_async(uid, bid),
                        ));
                    }
                    ("MarketplaceService", "UserOwnsGamePassAsync") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        let gpid = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0);
                        return Ok(LuaValue::Bool(
                            dm.marketplace_service.user_owns_game_pass_async(uid, gpid),
                        ));
                    }
                    ("MarketplaceService", "GrantGamePass") => {
                        let uid = args.first().and_then(|v| v.as_i64()).unwrap_or(0);
                        let gpid = args.get(1).and_then(|v| v.as_i64()).unwrap_or(0);
                        dm.marketplace_service.grant_game_pass(uid, gpid);
                        return Ok(LuaValue::Nil);
                    }
                    ("MessagingService", "PublishAsync") => {
                        let topic = args.first().and_then(|v| v.as_str()).unwrap_or("Default");
                        let payload = args
                            .get(1)
                            .map(|v| v.to_property_value())
                            .unwrap_or(PropertyValue::Nil);
                        dm.messaging_service.publish_async(topic, payload);
                        return Ok(LuaValue::Nil);
                    }
                    ("TeleportService", "ReserveServer") => {
                        let place_id = args.first().and_then(|v| v.as_i64()).unwrap_or(dm.place_id);
                        let (code, _) = dm.teleport_service.reserve_server(place_id);
                        return Ok(LuaValue::String(code));
                    }
                    ("TeleportService", "Teleport") => {
                        let place_id = args.first().and_then(|v| v.as_i64()).unwrap_or(dm.place_id);
                        let uid = args.get(1).and_then(|v| v.as_i64()).unwrap_or(1);
                        dm.teleport_service.teleport(place_id, uid, None)?;
                        return Ok(LuaValue::Nil);
                    }
                    ("ReplicatedFirst", "RemoveDefaultLoadingScreen") => {
                        dm.replicated_first.remove_default_loading_screen();
                        return Ok(LuaValue::Nil);
                    }
                    ("GuiService", "GetGuiInset") => {
                        let (tl, _br) = dm.gui_service.get_gui_inset();
                        return Ok(LuaValue::Vector2(tl));
                    }
                    ("StarterGui", "GetGuiObjectsAtPosition") => {
                        let x = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let y = args.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
                        let hits = dm
                            .get_gui_objects_at_position(x, y)
                            .into_iter()
                            .map(LuaValue::Instance)
                            .collect();
                        return Ok(LuaValue::Array(hits));
                    }
                    ("InsertService", "LoadAsset") => {
                        let input = match args.first() {
                            Some(LuaValue::Number(n)) => format!("{}", *n as u64),
                            Some(LuaValue::String(s)) => s.clone(),
                            _ => return Err("InsertService:LoadAsset requires an assetId".to_string()),
                        };
                        let model_id = dm.load_asset_into_tree(&input, None)?;
                        return Ok(LuaValue::Instance(model_id));
                    }
                    _ => {
                        // Fall through to generic Instance methods on service_id
                        let _ = svc_id;
                    }
                }
            }
            LuaValue::DataStore { name, scope } => {
                let ds = dm.data_store_service.get_data_store(name, Some(scope));
                match method {
                    "SetAsync" => {
                        let key = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        let val = args
                            .get(1)
                            .map(|v| v.to_property_value())
                            .unwrap_or(PropertyValue::Nil);
                        let ver = ds.set_async(key, val, Vec::new());
                        return Ok(LuaValue::String(ver));
                    }
                    "GetAsync" => {
                        let key = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        return Ok(match ds.get_async(key) {
                            Some(pv) => LuaValue::from_property_value(pv),
                            None => LuaValue::Nil,
                        });
                    }
                    "IncrementAsync" => {
                        let key = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        let delta = args.get(1).and_then(|v| v.as_i64()).unwrap_or(1);
                        let next = ds.increment_async(key, delta)?;
                        return Ok(LuaValue::Number(next as f64));
                    }
                    "RemoveAsync" => {
                        let key = args.first().and_then(|v| v.as_str()).unwrap_or("");
                        return Ok(match ds.remove_async(key) {
                            Some(pv) => LuaValue::from_property_value(pv),
                            None => LuaValue::Nil,
                        });
                    }
                    _ => return Err(format!("Unknown DataStore method '{}'", method)),
                }
            }
            LuaValue::Tween(tween_id) => match method {
                "Play" => {
                    dm.tween_service.play_tween(*tween_id);
                    return Ok(LuaValue::Nil);
                }
                "Pause" => {
                    dm.tween_service.pause_tween(*tween_id);
                    return Ok(LuaValue::Nil);
                }
                "Cancel" => {
                    dm.tween_service.cancel_tween(*tween_id);
                    return Ok(LuaValue::Nil);
                }
                _ => return Err(format!("Unknown Tween method '{}'", method)),
            },
            _ => {}
        }

        if let Some(inst_id) = receiver.as_instance_id() {
            match method {
                "FindFirstChild" => {
                    let name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    let recursive = args.get(1).and_then(|v| v.as_bool()).unwrap_or(false);
                    return Ok(match dm.tree.find_first_child(inst_id, name, recursive) {
                        Some(cid) => LuaValue::Instance(cid),
                        None => LuaValue::Nil,
                    });
                }
                "FindFirstChildOfClass" | "FindFirstChildWhichIsA" => {
                    let class_name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    let found = dm
                        .tree
                        .get_children(inst_id)
                        .into_iter()
                        .find(|&cid| dm.tree.is_a(cid, class_name));
                    return Ok(match found {
                        Some(cid) => LuaValue::Instance(cid),
                        None => LuaValue::Nil,
                    });
                }
                "GetScale" => {
                    let scale = dm
                        .tree
                        .get(inst_id)
                        .and_then(|i| i.get_property("Scale"))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(1.0);
                    return Ok(LuaValue::Number(scale));
                }
                "ScaleTo" => {
                    let scale = args.first().and_then(|v| v.as_f64()).unwrap_or(1.0);
                    dm.set_property(inst_id, "Scale", PropertyValue::Float(scale));
                    return Ok(LuaValue::Nil);
                }
                "Move" => {
                    let dir = match args.first() {
                        Some(LuaValue::Vector3(v)) => *v,
                        _ => Vector3::ZERO,
                    };
                    let cam_rel = args.get(1).and_then(|v| v.as_bool()).unwrap_or(false);
                    dm.humanoid_controller.scripted_move_dir = dir;
                    dm.humanoid_controller.scripted_move_camera_relative = cam_rel;
                    dm.set_property(inst_id, "MoveDirection", PropertyValue::Vector3(dir));
                    return Ok(LuaValue::Nil);
                }
                "MoveTo" => {
                    if let Some(LuaValue::Vector3(target)) = args.first() {
                        dm.humanoid_controller.move_to_target = Some(*target);
                    }
                    return Ok(LuaValue::Nil);
                }
                "TakeDamage" => {
                    let dmg = args.first().and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
                    let cur = dm
                        .tree
                        .get(inst_id)
                        .and_then(|i| i.get_property("Health"))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(100.0);
                    dm.set_property(inst_id, "Health", PropertyValue::Float((cur - dmg).max(0.0)));
                    return Ok(LuaValue::Nil);
                }
                "GetState" => {
                    let state = dm
                        .tree
                        .get(inst_id)
                        .and_then(|i| i.get_property("State"))
                        .and_then(|v| v.into_string())
                        .unwrap_or_else(|| "Running".to_string());
                    return Ok(LuaValue::String(state));
                }
                "ChangeState" => {
                    let state = args
                        .first()
                        .and_then(|v| v.as_str())
                        .unwrap_or("Running")
                        .to_string();
                    dm.humanoid_controller.current_state = state.clone();
                    dm.set_property(inst_id, "State", PropertyValue::String(state));
                    return Ok(LuaValue::Nil);
                }
                "LoadAnimation" => {
                    let anim_id_str = args
                        .first()
                        .and_then(|v| v.as_instance_id())
                        .and_then(|aid| dm.tree.get(aid))
                        .and_then(|i| i.get_property("AnimationId"))
                        .and_then(|v| v.into_string())
                        .unwrap_or_else(|| "http://www.roblox.com/asset/?id=507766388".to_string());
                    dm.humanoid_controller.active_animation_id = anim_id_str.clone();
                    let mut track = HashMap::new();
                    track.insert("AnimationId".to_string(), LuaValue::String(anim_id_str));
                    track.insert("IsPlaying".to_string(), LuaValue::Bool(true));
                    track.insert("Length".to_string(), LuaValue::Number(1.0));
                    track.insert("Speed".to_string(), LuaValue::Number(1.0));
                    track.insert("TimePosition".to_string(), LuaValue::Number(0.0));
                    return Ok(LuaValue::Table(track));
                }
                "LoadCharacter" => {
                    let spawn_pos = dm.find_character_spawn_position();
                    let ws_id = dm.workspace.instance_id;
                    let uid = dm
                        .tree
                        .get(inst_id)
                        .and_then(|i| i.get_property("UserId"))
                        .and_then(|v| v.as_i64())
                        .unwrap_or(1);
                    let char_id = {
                        let DataModel {
                            ref mut players,
                            ref mut tree,
                            ..
                        } = *dm;
                        players
                            .get_player_by_user_id_mut(uid)
                            .map(|p| p.load_character(tree, ws_id, spawn_pos))
                    };
                    if let Some(cid) = char_id {
                        dm.bind_player_and_character_scripts(inst_id, cid);
                        return Ok(LuaValue::Instance(cid));
                    }
                    return Ok(LuaValue::Nil);
                }
                "WaitForChild" => {
                    let name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    return Ok(match dm.tree.wait_for_child(inst_id, name) {
                        Some(cid) => LuaValue::Instance(cid),
                        None => LuaValue::Nil,
                    });
                }
                "GetChildren" => {
                    let children = dm
                        .tree
                        .get_children(inst_id)
                        .into_iter()
                        .map(LuaValue::Instance)
                        .collect();
                    return Ok(LuaValue::Array(children));
                }
                "GetDescendants" => {
                    let desc = dm
                        .tree
                        .get_descendants(inst_id)
                        .into_iter()
                        .map(LuaValue::Instance)
                        .collect();
                    return Ok(LuaValue::Array(desc));
                }
                "IsA" => {
                    let class_name = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    return Ok(LuaValue::Bool(dm.tree.is_a(inst_id, class_name)));
                }
                "GetFullName" => {
                    return Ok(LuaValue::String(dm.tree.get_full_name(inst_id)));
                }
                "Clone" => {
                    return Ok(match dm.tree.clone_instance(inst_id) {
                        Some(cid) => LuaValue::Instance(cid),
                        None => LuaValue::Nil,
                    });
                }
                "Destroy" => {
                    dm.workspace.unregister_part(inst_id);
                    dm.tree.destroy(inst_id);
                    return Ok(LuaValue::Nil);
                }
                "ClearAllChildren" => {
                    dm.tree.clear_all_children(inst_id);
                    return Ok(LuaValue::Nil);
                }
                "SetAttribute" => {
                    let attr = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    let val = args
                        .get(1)
                        .map(|v| v.to_property_value())
                        .unwrap_or(PropertyValue::Nil);
                    if let Some(inst) = dm.tree.get_mut(inst_id) {
                        inst.set_attribute(attr, val);
                    }
                    return Ok(LuaValue::Nil);
                }
                "GetAttribute" => {
                    let attr = args.first().and_then(|v| v.as_str()).unwrap_or("");
                    let val = dm
                        .tree
                        .get(inst_id)
                        .and_then(|i| i.get_attribute(attr))
                        .cloned()
                        .unwrap_or(PropertyValue::Nil);
                    return Ok(LuaValue::from_property_value(val));
                }
                _ => {}
            }
        }

        Err(format!(
            "Unsupported method '{}' on {:?}",
            method, receiver
        ))
    }

    fn read_property(&mut self, target: &LuaValue, prop: &str) -> Result<LuaValue, String> {
        match target {
            LuaValue::Vector3(v) => match prop {
                "X" | "x" => return Ok(LuaValue::Number(v.x as f64)),
                "Y" | "y" => return Ok(LuaValue::Number(v.y as f64)),
                "Z" | "z" => return Ok(LuaValue::Number(v.z as f64)),
                "Magnitude" => return Ok(LuaValue::Number(v.magnitude() as f64)),
                "Unit" => return Ok(LuaValue::Vector3(v.unit())),
                _ => {}
            },
            LuaValue::Vector2(v) => match prop {
                "X" | "x" => return Ok(LuaValue::Number(v.x as f64)),
                "Y" | "y" => return Ok(LuaValue::Number(v.y as f64)),
                "Magnitude" => return Ok(LuaValue::Number(v.magnitude() as f64)),
                _ => {}
            },
            LuaValue::Color3(c) => match prop {
                "R" | "r" => return Ok(LuaValue::Number(c.r as f64)),
                "G" | "g" => return Ok(LuaValue::Number(c.g as f64)),
                "B" | "b" => return Ok(LuaValue::Number(c.b as f64)),
                _ => {}
            },
            LuaValue::CFrame(cf) => match prop {
                "Position" | "p" => return Ok(LuaValue::Vector3(cf.position)),
                "LookVector" => return Ok(LuaValue::Vector3(cf.look_vector())),
                "RightVector" => return Ok(LuaValue::Vector3(cf.right_vector())),
                "UpVector" => return Ok(LuaValue::Vector3(cf.up_vector())),
                _ => {}
            },
            LuaValue::Table(map) => {
                return Ok(map.get(prop).cloned().unwrap_or(LuaValue::Nil));
            }
            _ => {}
        }

        let Some(inst_id) = target.as_instance_id() else {
            return Err(format!("Cannot read property '{}' on {:?}", prop, target));
        };

        let mut dm = self.datamodel.lock().map_err(|e| e.to_string())?;
        if inst_id == dm.root_id() {
            if let Some(svc_id) = dm.get_service(prop) {
                let canonical = crate::services::normalize_service_name(prop).to_string();
                return Ok(LuaValue::Service(canonical, svc_id));
            }
        }
        if let Some(pv) = dm.get_property(inst_id, prop) {
            return Ok(LuaValue::from_property_value(pv));
        }
        if let Some(child_id) = dm.tree.find_first_child(inst_id, prop, false) {
            return Ok(LuaValue::Instance(child_id));
        }
        Ok(LuaValue::Nil)
    }

    fn assign_property(
        &mut self,
        target: &LuaValue,
        prop: &str,
        value: LuaValue,
    ) -> Result<(), String> {
        let Some(inst_id) = target.as_instance_id() else {
            return Err(format!("Cannot set property '{}' on {:?}", prop, target));
        };
        let mut dm = self.datamodel.lock().map_err(|e| e.to_string())?;
        let pv = value.to_property_value();
        dm.set_property(inst_id, prop, pv);
        Ok(())
    }
}

fn strip_lua_comment(line: &str) -> &str {
    let mut in_single = false;
    let mut in_double = false;
    let bytes = line.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'-' if !in_single && !in_double && i + 1 < bytes.len() && bytes[i + 1] == b'-' => {
                return &line[..i];
            }
            _ => {}
        }
        i += 1;
    }
    line
}

fn find_top_level_char(s: &str, target: char) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    for (idx, ch) in s.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '(' | '{' | '[' if !in_single && !in_double => depth += 1,
            ')' | '}' | ']' if !in_single && !in_double => depth -= 1,
            c if c == target && depth == 0 && !in_single && !in_double => return Some(idx),
            _ => {}
        }
    }
    None
}

fn find_top_level_assignment(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let bytes = s.as_bytes();
    for i in 0..bytes.len() {
        match bytes[i] {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'(' | b'{' | b'[' if !in_single && !in_double => depth += 1,
            b')' | b'}' | b']' if !in_single && !in_double => depth -= 1,
            b'=' if depth == 0 && !in_single && !in_double => {
                let prev = if i > 0 { bytes[i - 1] } else { b' ' };
                let next = if i + 1 < bytes.len() { bytes[i + 1] } else { b' ' };
                if prev != b'=' && prev != b'~' && prev != b'<' && prev != b'>' && next != b'=' {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_top_level_double_eq(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let bytes = s.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        match bytes[i] {
            b'\'' if !in_double => in_single = !in_single,
            b'"' if !in_single => in_double = !in_double,
            b'(' | b'{' | b'[' if !in_single && !in_double => depth += 1,
            b')' | b'}' | b']' if !in_single && !in_double => depth -= 1,
            b'=' if depth == 0 && !in_single && !in_double && bytes[i + 1] == b'=' => {
                return Some(i);
            }
            _ => {}
        }
        i += 1;
    }
    None
}

fn split_top_level_commas(s: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let mut last = 0;
    for (idx, ch) in s.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '(' | '{' | '[' if !in_single && !in_double => depth += 1,
            ')' | '}' | ']' if !in_single && !in_double => depth -= 1,
            ',' if depth == 0 && !in_single && !in_double => {
                result.push(&s[last..idx]);
                last = idx + 1;
            }
            _ => {}
        }
    }
    result.push(&s[last..]);
    result
}

fn split_method_call(expr: &str) -> Option<(&str, &str, &str)> {
    if !expr.ends_with(')') {
        return None;
    }
    let open_paren = find_matching_open_paren(expr)?;
    let prefix = &expr[..open_paren];
    let colon_pos = find_last_top_level_colon(prefix)?;
    let recv = prefix[..colon_pos].trim();
    let method = prefix[colon_pos + 1..].trim();
    if recv.is_empty() || method.is_empty() {
        return None;
    }
    let args = &expr[open_paren + 1..expr.len() - 1];
    Some((recv, method, args))
}

fn split_function_call(expr: &str) -> Option<(&str, &str)> {
    if !expr.ends_with(')') {
        return None;
    }
    let open_paren = find_matching_open_paren(expr)?;
    let func_name = expr[..open_paren].trim();
    if func_name.is_empty() || func_name.contains(':') {
        return None;
    }
    let args = &expr[open_paren + 1..expr.len() - 1];
    Some((func_name, args))
}

fn find_matching_open_paren(expr: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let chars: Vec<(usize, char)> = expr.char_indices().collect();
    for &(idx, ch) in chars.iter().rev() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            ')' if !in_single && !in_double => depth += 1,
            '(' if !in_single && !in_double => {
                depth -= 1;
                if depth == 0 {
                    return Some(idx);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_last_top_level_colon(s: &str) -> Option<usize> {
    let mut depth = 0i32;
    let mut in_single = false;
    let mut in_double = false;
    let mut found = None;
    for (idx, ch) in s.char_indices() {
        match ch {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            '(' | '{' | '[' if !in_single && !in_double => depth += 1,
            ')' | '}' | ']' if !in_single && !in_double => depth -= 1,
            ':' if depth == 0 && !in_single && !in_double => found = Some(idx),
            _ => {}
        }
    }
    found
}

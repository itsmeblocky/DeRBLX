use crate::services::RobloxService;
use crate::types::{InstanceId, PropertyValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static GUID_COUNTER: AtomicU64 = AtomicU64::new(0x4A8F_1234_9000_0001);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HttpMethod {
    GET,
    POST,
    PUT,
    DELETE,
    PATCH,
    HEAD,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HttpRequest {
    pub url: String,
    pub method: HttpMethod,
    pub headers: HashMap<String, String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HttpResponse {
    pub success: bool,
    pub status_code: u16,
    pub status_message: String,
    pub headers: HashMap<String, String>,
    pub body: String,
}

#[derive(Debug, Clone)]
pub struct HttpService {
    pub instance_id: InstanceId,
    pub http_enabled: bool,
    mock_routes: HashMap<String, HttpResponse>,
    secrets: HashMap<String, String>,
}

impl HttpService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            http_enabled: true,
            mock_routes: HashMap::new(),
            secrets: HashMap::new(),
        }
    }

    pub fn generate_guid(&self, wrap_in_curly_braces: bool) -> String {
        let n = GUID_COUNTER.fetch_add(0x0101_0003_0007_0011, Ordering::SeqCst);
        let p1 = ((n >> 32) & 0xFFFF_FFFF) as u32;
        let p2 = ((n >> 16) & 0xFFFF) as u16;
        let p3 = (0x4000 | (n & 0x0FFF)) as u16;
        let p4 = (0x8000 | ((n >> 48) & 0x3FFF)) as u16;
        let p5 = n.wrapping_mul(0x9E37_79B9_7F4A_7C15) & 0xFFFF_FFFF_FFFF;

        let raw = format!("{:08x}-{:04x}-{:04x}-{:04x}-{:012x}", p1, p2, p3, p4, p5);
        if wrap_in_curly_braces {
            format!("{{{}}}", raw)
        } else {
            raw
        }
    }

    pub fn json_encode(&self, value: &serde_json::Value) -> Result<String, String> {
        serde_json::to_string(value).map_err(|e| format!("JSONEncode failed: {e}"))
    }

    pub fn json_decode(&self, input: &str) -> Result<serde_json::Value, String> {
        serde_json::from_str(input).map_err(|e| format!("JSONDecode failed: {e}"))
    }

    pub fn url_encode(&self, input: &str) -> String {
        let mut out = String::with_capacity(input.len());
        for byte in input.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(byte as char);
                }
                b' ' => out.push_str("%20"),
                _ => out.push_str(&format!("%{:02X}", byte)),
            }
        }
        out
    }

    pub fn register_mock_response(&mut self, url: impl Into<String>, response: HttpResponse) {
        self.mock_routes.insert(url.into(), response);
    }

    pub fn register_secret(&mut self, key: impl Into<String>, secret: impl Into<String>) {
        self.secrets.insert(key.into(), secret.into());
    }

    pub fn get_secret(&self, key: &str) -> Option<&str> {
        self.secrets.get(key).map(|s| s.as_str())
    }

    pub fn request_async(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        if !self.http_enabled {
            return Err("HttpService is not allowed to access ROBLOX resources or HttpEnabled is false".to_string());
        }
        if let Some(resp) = self.mock_routes.get(&request.url) {
            return Ok(resp.clone());
        }
        Ok(HttpResponse {
            success: true,
            status_code: 200,
            status_message: "OK".to_string(),
            headers: HashMap::new(),
            body: request.body.clone().unwrap_or_else(|| "{}".to_string()),
        })
    }

    pub fn get_async(&self, url: &str) -> Result<String, String> {
        let resp = self.request_async(&HttpRequest {
            url: url.to_string(),
            method: HttpMethod::GET,
            headers: HashMap::new(),
            body: None,
        })?;
        if resp.success {
            Ok(resp.body)
        } else {
            Err(format!("HTTP {} {}", resp.status_code, resp.status_message))
        }
    }

    pub fn post_async(&self, url: &str, data: &str) -> Result<String, String> {
        let resp = self.request_async(&HttpRequest {
            url: url.to_string(),
            method: HttpMethod::POST,
            headers: HashMap::new(),
            body: Some(data.to_string()),
        })?;
        if resp.success {
            Ok(resp.body)
        } else {
            Err(format!("HTTP {} {}", resp.status_code, resp.status_message))
        }
    }
}

impl RobloxService for HttpService {
    fn service_name(&self) -> &'static str {
        "HttpService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, prop: &str) -> Option<PropertyValue> {
        match prop {
            "HttpEnabled" => Some(PropertyValue::Bool(self.http_enabled)),
            _ => None,
        }
    }

    fn set_service_property(&mut self, prop: &str, value: PropertyValue) -> bool {
        if prop == "HttpEnabled" {
            if let Some(b) = value.as_bool() {
                self.http_enabled = b;
                return true;
            }
        }
        false
    }
}

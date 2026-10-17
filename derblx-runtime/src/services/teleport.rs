use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, PropertyValue};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};

static RESERVED_SERVER_COUNTER: AtomicU64 = AtomicU64::new(1000);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct TeleportOptions {
    pub should_reserve_server: bool,
    pub reserved_server_access_code: Option<String>,
    pub server_instance_id: Option<String>,
    pub teleport_data: Option<PropertyValue>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TeleportResult {
    pub place_id: i64,
    pub private_server_id: String,
    pub reserved_server_access_code: String,
    pub player_user_ids: Vec<i64>,
}

#[derive(Debug, Clone)]
pub struct TeleportService {
    pub instance_id: InstanceId,
    local_teleport_data: Option<PropertyValue>,
    teleport_settings: HashMap<String, PropertyValue>,
    pub teleport_history: Vec<TeleportResult>,
    pub teleport_init_failed: RBXScriptSignal<(i64, String)>,
    pub local_player_arrived_from_teleport: RBXScriptSignal<Option<PropertyValue>>,
}

impl TeleportService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            local_teleport_data: None,
            teleport_settings: HashMap::new(),
            teleport_history: Vec::new(),
            teleport_init_failed: RBXScriptSignal::new("TeleportInitFailed"),
            local_player_arrived_from_teleport: RBXScriptSignal::new(
                "LocalPlayerArrivedFromTeleport",
            ),
        }
    }

    pub fn reserve_server(&self, place_id: i64) -> (String, String) {
        let id = RESERVED_SERVER_COUNTER.fetch_add(1, Ordering::SeqCst);
        let access_code = format!("RBLX-ACCESS-{}-{}", place_id, id);
        let private_server_id = format!("PRIV-SRV-{}", id);
        (access_code, private_server_id)
    }

    pub fn teleport(
        &mut self,
        place_id: i64,
        user_id: i64,
        teleport_data: Option<PropertyValue>,
    ) -> Result<TeleportResult, String> {
        self.teleport_async(
            place_id,
            vec![user_id],
            Some(TeleportOptions {
                teleport_data,
                ..Default::default()
            }),
        )
    }

    pub fn teleport_async(
        &mut self,
        place_id: i64,
        user_ids: Vec<i64>,
        options: Option<TeleportOptions>,
    ) -> Result<TeleportResult, String> {
        if place_id <= 0 {
            for &uid in &user_ids {
                self.teleport_init_failed
                    .fire((uid, "Invalid PlaceId".to_string()));
            }
            return Err("Invalid PlaceId".to_string());
        }
        let opts = options.unwrap_or_default();
        if let Some(td) = &opts.teleport_data {
            self.local_teleport_data = Some(td.clone());
        }
        let (access_code, private_server_id) = if opts.should_reserve_server {
            self.reserve_server(place_id)
        } else {
            (
                opts.reserved_server_access_code.unwrap_or_default(),
                opts.server_instance_id
                    .unwrap_or_else(|| "PUBLIC-SERVER".to_string()),
            )
        };

        let result = TeleportResult {
            place_id,
            private_server_id,
            reserved_server_access_code: access_code,
            player_user_ids: user_ids,
        };
        self.teleport_history.push(result.clone());
        self.local_player_arrived_from_teleport
            .fire(self.local_teleport_data.clone());
        Ok(result)
    }

    pub fn teleport_to_private_server(
        &mut self,
        place_id: i64,
        access_code: impl Into<String>,
        user_ids: Vec<i64>,
        teleport_data: Option<PropertyValue>,
    ) -> Result<TeleportResult, String> {
        self.teleport_async(
            place_id,
            user_ids,
            Some(TeleportOptions {
                should_reserve_server: false,
                reserved_server_access_code: Some(access_code.into()),
                server_instance_id: None,
                teleport_data,
            }),
        )
    }

    pub fn get_local_player_teleport_data(&self) -> Option<&PropertyValue> {
        self.local_teleport_data.as_ref()
    }

    pub fn set_teleport_setting(&mut self, setting: impl Into<String>, value: PropertyValue) {
        self.teleport_settings.insert(setting.into(), value);
    }

    pub fn get_teleport_setting(&self, setting: &str) -> Option<&PropertyValue> {
        self.teleport_settings.get(setting)
    }
}

impl RobloxService for TeleportService {
    fn service_name(&self) -> &'static str {
        "TeleportService"
    }

    fn instance_id(&self) -> InstanceId {
        self.instance_id
    }

    fn get_service_property(&self, _prop: &str) -> Option<PropertyValue> {
        None
    }

    fn set_service_property(&mut self, _prop: &str, _value: PropertyValue) -> bool {
        false
    }
}

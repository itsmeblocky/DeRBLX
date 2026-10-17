use crate::services::RobloxService;
use crate::signal::RBXScriptSignal;
use crate::types::{InstanceId, PropertyValue};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PurchaseDecision {
    NotProcessedYet,
    PurchaseGranted,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProductInfo {
    pub asset_id: i64,
    pub name: String,
    pub description: String,
    pub price_in_robux: u32,
    pub is_for_sale: bool,
    pub creator_name: String,
}

#[derive(Debug, Clone)]
pub struct MarketplaceService {
    pub instance_id: InstanceId,
    owned_game_passes: HashMap<i64, HashSet<i64>>,
    owned_assets: HashMap<i64, HashSet<i64>>,
    products: HashMap<i64, ProductInfo>,
    pub prompt_purchase_finished: RBXScriptSignal<(i64, i64, bool)>,
    pub prompt_game_pass_purchase_finished: RBXScriptSignal<(i64, i64, bool)>,
    pub prompt_product_purchase_finished: RBXScriptSignal<(i64, i64, bool)>,
}

impl MarketplaceService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            owned_game_passes: HashMap::new(),
            owned_assets: HashMap::new(),
            products: HashMap::new(),
            prompt_purchase_finished: RBXScriptSignal::new("PromptPurchaseFinished"),
            prompt_game_pass_purchase_finished: RBXScriptSignal::new(
                "PromptGamePassPurchaseFinished",
            ),
            prompt_product_purchase_finished: RBXScriptSignal::new("PromptProductPurchaseFinished"),
        }
    }

    pub fn register_product(&mut self, info: ProductInfo) {
        self.products.insert(info.asset_id, info);
    }

    pub fn grant_game_pass(&mut self, user_id: i64, game_pass_id: i64) {
        self.owned_game_passes
            .entry(user_id)
            .or_default()
            .insert(game_pass_id);
    }

    pub fn grant_asset(&mut self, user_id: i64, asset_id: i64) {
        self.owned_assets
            .entry(user_id)
            .or_default()
            .insert(asset_id);
    }

    pub fn user_owns_game_pass_async(&self, user_id: i64, game_pass_id: i64) -> bool {
        self.owned_game_passes
            .get(&user_id)
            .map(|s| s.contains(&game_pass_id))
            .unwrap_or(false)
    }

    pub fn player_owns_asset(&self, user_id: i64, asset_id: i64) -> bool {
        self.owned_assets
            .get(&user_id)
            .map(|s| s.contains(&asset_id))
            .unwrap_or(false)
    }

    pub fn get_product_info(&self, asset_id: i64) -> ProductInfo {
        self.products
            .get(&asset_id)
            .cloned()
            .unwrap_or_else(|| ProductInfo {
                asset_id,
                name: format!("Product {}", asset_id),
                description: "DeRBLX Simulated Product".to_string(),
                price_in_robux: 100,
                is_for_sale: true,
                creator_name: "DeRBLX".to_string(),
            })
    }

    pub fn prompt_game_pass_purchase(&mut self, user_id: i64, game_pass_id: i64, simulate_buy: bool) {
        if simulate_buy {
            self.grant_game_pass(user_id, game_pass_id);
        }
        self.prompt_game_pass_purchase_finished
            .fire((user_id, game_pass_id, simulate_buy));
    }

    pub fn prompt_purchase(&mut self, user_id: i64, asset_id: i64, simulate_buy: bool) {
        if simulate_buy {
            self.grant_asset(user_id, asset_id);
        }
        self.prompt_purchase_finished
            .fire((user_id, asset_id, simulate_buy));
    }

    pub fn prompt_product_purchase(&mut self, user_id: i64, product_id: i64, simulate_buy: bool) {
        self.prompt_product_purchase_finished
            .fire((user_id, product_id, simulate_buy));
    }
}

impl RobloxService for MarketplaceService {
    fn service_name(&self) -> &'static str {
        "MarketplaceService"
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BadgeInfo {
    pub badge_id: i64,
    pub name: String,
    pub description: String,
    pub icon_image_id: i64,
    pub is_enabled: bool,
}

#[derive(Debug, Clone)]
pub struct BadgeService {
    pub instance_id: InstanceId,
    awarded_badges: HashMap<i64, HashSet<i64>>,
    badge_catalog: HashMap<i64, BadgeInfo>,
}

impl BadgeService {
    pub fn new(instance_id: InstanceId) -> Self {
        Self {
            instance_id,
            awarded_badges: HashMap::new(),
            badge_catalog: HashMap::new(),
        }
    }

    pub fn register_badge(&mut self, info: BadgeInfo) {
        self.badge_catalog.insert(info.badge_id, info);
    }

    pub fn award_badge(&mut self, user_id: i64, badge_id: i64) -> bool {
        if let Some(info) = self.badge_catalog.get(&badge_id) {
            if !info.is_enabled {
                return false;
            }
        }
        self.awarded_badges
            .entry(user_id)
            .or_default()
            .insert(badge_id)
    }

    pub fn user_has_badge_async(&self, user_id: i64, badge_id: i64) -> bool {
        self.awarded_badges
            .get(&user_id)
            .map(|s| s.contains(&badge_id))
            .unwrap_or(false)
    }

    pub fn check_user_badges_async(&self, user_id: i64, badge_ids: &[i64]) -> Vec<i64> {
        badge_ids
            .iter()
            .copied()
            .filter(|&bid| self.user_has_badge_async(user_id, bid))
            .collect()
    }

    pub fn get_badge_info_async(&self, badge_id: i64) -> BadgeInfo {
        self.badge_catalog
            .get(&badge_id)
            .cloned()
            .unwrap_or_else(|| BadgeInfo {
                badge_id,
                name: format!("Badge {}", badge_id),
                description: "Awarded in DeRBLX".to_string(),
                icon_image_id: 0,
                is_enabled: true,
            })
    }
}

impl RobloxService for BadgeService {
    fn service_name(&self) -> &'static str {
        "BadgeService"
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
